#!/usr/bin/env node
import { parseCommand } from "../lib/commands.mjs";
import { prepare, describe, execute } from "../lib/launcher.mjs";
import { buildOutput } from "../lib/outputs.mjs";

async function main(input) {
  if (!input.length || ["help", "-h", "--help"].includes(input[0])) {
    console.log([
      "Usage: nsh-host <command> [--require-host] [--ci[=RUN_ID]]",
      "  setup [--target gpui|web]    Prepare the verified toolchain and imports",
      "  doctor [--json]              Show the selected tools and modules",
      "  dev | check | test | ...     Forward NSH commands and arguments",
      "  bytecode                     Verify .nsh/out/ci-bundle/bundle.nshc",
      "  web [--no-jekyll]            Check, package and verify a flat dist/",
    ].join("\n"));
    return 0;
  }
  const { command, args, options, noJekyll } = parseCommand(input, process.env);
  if (!command) throw Error("Expected an NSH command.");
  const launch = prepare(options);
  if (command === "doctor") {
    console.log(JSON.stringify(describe(launch), null, args.includes("--json") ? 0 : 2));
    return 0;
  }
  if (command === "setup") {
    console.log(launch.dir ? "NSH host ready:" : "NSH ready:",
      launch.source, launch.version, launch.backend, "CLI:", launch.cli);
    return 0;
  }
  if (["web", "bytecode"].includes(command)) return buildOutput(launch, command, noJekyll);
  return execute(launch, args);
}

try {
  process.exitCode = await main(process.argv.slice(2));
} catch (error) {
  console.error("nsh-host:", error.message);
  process.exitCode = 1;
}
