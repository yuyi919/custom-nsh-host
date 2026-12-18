import hashlib
import io
import json
import os
from pathlib import Path
import unittest
from unittest.mock import patch
import zipfile

import preview


class PreviewTests(unittest.TestCase):
    def setUp(self):
        env = patch.dict(os.environ, GITHUB_SHA="new", GITHUB_RUN_ID="123",
                         GITHUB_REPOSITORY="owner/host", GITHUB_REF_NAME="dev/test")
        env.start()
        self.addCleanup(env.stop)

    def test_normal_and_full_builds(self):
        for args, release, count in [({}, False, 3), ({"full": True}, False, 9),
                                     ({}, True, 9), ({"windows_gpui": False}, False, 2)]:
            result = preview.plan(args, release)
            self.assertEqual(len(json.loads(result["matrix"])["include"]), count)
            self.assertEqual(result["selected"], "")

    @patch("preview.api", return_value=[])
    def test_independent_build_and_publish_selection(self, api):
        inputs = dict(prerelease=True, build_targets="linux-x64-cli, windows-x64-native,macos-arm64-gpui",
                      publish_targets="linux-x64-cli,macos-arm64-gpui")
        result = preview.plan(inputs, False)
        self.assertEqual(len(json.loads(result["matrix"])["include"]), 3)
        self.assertEqual(result["selected"], inputs["publish_targets"])
        self.assertEqual(result["tag"], "v0.0.3-dev.123")
        manual = preview.plan({**inputs, "prerelease_tag": "v0.0.3-windows.3"}, False)
        self.assertEqual(manual["tag"], "v0.0.3-windows.3")
        for bad in ("windows-x64-cli", "x", ",", "linux-x64-cli,linux-x64-cli"):
            with self.assertRaises(ValueError):
                preview.plan({**inputs, "publish_targets": bad}, False)
        with self.assertRaises(ValueError):
            preview.plan(dict(prerelease=True, prerelease_tag="v1.0.0"), False)
        api.return_value = [{"ref": "refs/tags/v0.0.3-dev.123"}]
        with self.assertRaises(ValueError):
            preview.plan(inputs, False)

    @patch("preview.api")
    def test_reuse_is_bound_to_source(self, api):
        run = dict(head_sha="original", head_branch="dev/test", event="workflow_dispatch",
                   path=".github/workflows/hosts.yml", conclusion="success",
                   head_repository={"full_name": "owner/host"})
        items = [{"name": "windows-x64-native", "expired": False},
                 {"name": "linux-x64-cli", "expired": True}]
        api.side_effect = [run, {"artifacts": items}, []]
        result = preview.plan(dict(prerelease=True, source_run_id="42"), False)
        self.assertEqual((result["reuse"], result["sha"], result["selected"]),
                         ("yes", "original", "windows-x64-native"))
        for change in [dict(event="pull_request"), dict(head_branch="other"),
                       dict(conclusion="failure"), dict(head_repository={"full_name": "fork/host"})]:
            api.side_effect = [{**run, **change}]
            with self.assertRaises(ValueError):
                preview.source("42")

    @patch("preview.artifacts")
    @patch("preview.subprocess.run")
    def test_release_only_contains_selected_files(self, run, artifacts):
        filename = "dschat-native-windows-x64.tar.gz"
        data = io.BytesIO()
        with zipfile.ZipFile(data, "w") as archive:
            archive.writestr(filename, b"test payload")
        item = dict(id=1, digest="sha256:" + hashlib.sha256(data.getvalue()).hexdigest())
        artifacts.return_value = {"windows-x64-native": item, "linux-x64-native": dict(id=2)}
        def command(args, **kwargs):
            if args[1] == "api":
                self.assertTrue(args[2].endswith("/1/zip"))
                kwargs["stdout"].write(data.getvalue())
                return
            self.assertEqual(args[1:4], ["release", "create", "v1.0.0-dev.1"])
            self.assertEqual(args[args.index("--target") + 1], "original")
            self.assertIn("--prerelease", args)
            self.assertIn("--latest=false", args)
            self.assertEqual([p.name for p in args if isinstance(p, Path)], [filename, "SHA256SUMS"])
            digest = hashlib.sha256(b"test payload").hexdigest()
            self.assertEqual(args[-1].read_text(), f"{digest}  {filename}\n")
        run.side_effect = command
        with patch("preview.pack_release", return_value=[]) as pack, patch.dict(os.environ, SOURCE_RUN="42", SELECTED="windows-x64-native",
                        TAG="v1.0.0-dev.1", SOURCE_SHA="original"):
            preview.publish()
            pack.assert_called_once()
            self.assertEqual(run.call_count, 2)
            item["digest"] = "bad"
            with self.assertRaises(ValueError):
                preview.publish()
            self.assertEqual(run.call_count, 3)
