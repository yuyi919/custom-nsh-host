#!/usr/bin/env node
import { setup } from "../lib/setup.mjs";

if (process.argv[2] !== "setup") {
  console.error("Usage: nsh-host setup");
  process.exitCode = 1;
} else {
  setup();
}
