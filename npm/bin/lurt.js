#!/usr/bin/env node
// `lurt [page or search terms]`: starts Lurt.exe and gives the terminal back at once.
"use strict";

const { spawn } = require("node:child_process");
const path = require("node:path");

if (process.platform !== "win32") {
  console.error("Lurt runs on Windows 10 and 11 only.");
  process.exit(1);
}

const exe = path.join(__dirname, "..", "Lurt.exe");
const child = spawn(exe, process.argv.slice(2), { detached: true, stdio: "ignore" });
child.on("error", (e) => {
  console.error(`Couldn't start Lurt: ${e.message}`);
  process.exit(1);
});
child.unref();
