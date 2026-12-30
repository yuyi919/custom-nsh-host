// The locked, published SDK still uses 0.10.0. Each host must run bytecode
// produced by its own CLI version. Setup only generates bindings and needs no CLI.
export function checkVersions(host, cli) {
  if (host !== "0.11.1" && host !== "0.10.0")
    throw Error("Unsupported NSH host " + host + ". Select a 0.11.1 build or the 0.10.0 SDK.");
  if (cli !== undefined && (/^nsh (\S+)/.exec(cli)?.[1] !== host || /\bnightly\b/.test(cli)))
    throw Error("Expected NSH CLI " + host + " for this host, got " + cli + ". Check NSH_BIN and PATH.");
}
