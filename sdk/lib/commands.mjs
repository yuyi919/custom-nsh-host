import { system } from "./runtime.mjs";

// Do not parse or rebuild NSH's own flags. In particular, arguments following
// "--" belong to the application and can have the same names as ours.
export function parseCommand(input, env) {
  const args = [];
  const options = {};
  let end = false, target, noJekyll = false;
  for (const arg of input) {
    if (arg === "--") end = true;
    if (end) args.push(arg);
    else if (arg === "--ci" || arg.startsWith("--ci=")) {
      if (options.ci !== undefined || (arg !== "--ci" && !/^--ci=[1-9]\d*$/.test(arg)))
        throw Error("Expected --ci or --ci=RUN_ID once.");
      options.ci = arg.slice(5);
    } else if (arg === "--require-host") options.requireHost = true;
    else if (arg === "--no-jekyll" && args[0] === "web") noJekyll = true;
    else {
      if (args.at(-1) === "--target") target = arg;
      if (arg.startsWith("--target=")) target = arg.slice(9);
      args.push(arg);
    }
  }
  const [command] = args;
  if (command === "web") target = "web";
  if (target === "gpui" || target === "web") options.backend = target;
  else if (target && target !== system) {
    if (["doctor", "setup"].includes(command)) throw Error("Unsupported setup target: " + target);
    options.backend = "cli"; // leave other upstream targets to NSH
  } else if (target === system && env.NSH_BACKEND !== "cli") options.backend = "native";
  else if (!target && env.NSH_BACKEND === "gpui" && ["dev", "test", "run"].includes(command)) {
    const index = args.indexOf("--");
    args.splice(index < 0 ? args.length : index, 0, "--target", "gpui");
  }
  if (["doctor", "setup"].includes(command)) {
    for (let i = 1; i < args.length; i++) {
      if (args[i] === "--target" && args[i + 1]) i++;
      else if (!args[i].startsWith("--target=") && !(command === "doctor" && args[i] === "--json"))
        throw Error("Unexpected " + command + " option: " + args[i]);
    }
  }
  if (["web", "bytecode"].includes(command) && args.length > 1)
    throw Error("Use package or build for custom output options.");
  return { command, args, options, noJekyll };
}
