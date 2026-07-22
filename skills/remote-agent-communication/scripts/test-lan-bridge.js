#!/usr/bin/env node

const assert = require("node:assert/strict");
const fs = require("node:fs");
const net = require("node:net");
const os = require("node:os");
const path = require("node:path");
const { spawn } = require("node:child_process");

const dir = fs.mkdtempSync(path.join(os.tmpdir(), "pi-intercom-bridge-"));
const socketPath = path.join(dir, "broker.sock");
const bridgePath = path.join(__dirname, "lan-bridge.js");
const echo = net.createServer((socket) => socket.pipe(socket));
let bridge;

function listen(server) {
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });
}

function waitForBridge(child) {
  return new Promise((resolve, reject) => {
    const timeout = setTimeout(() => reject(new Error("bridge test timed out")), 5000);
    const finish = (callback) => (value) => {
      clearTimeout(timeout);
      callback(value);
    };
    child.stdout.once("data", finish(resolve));
    child.stderr.once("data", finish((data) => reject(new Error(data.toString()))));
    child.once("exit", finish((code) => reject(new Error(`bridge exited with code ${code}`))));
  });
}

function exchange(message) {
  return new Promise((resolve, reject) => {
    const client = net.connect(socketPath, () => client.write(message));
    client.once("data", (data) => {
      client.end();
      resolve(data.toString());
    });
    client.once("error", reject);
  });
}

function waitForExit(child) {
  return new Promise((resolve, reject) => {
    let stderr = "";
    const timeout = setTimeout(() => {
      child.kill("SIGKILL");
      reject(new Error("guard test timed out"));
    }, 5000);
    child.stderr.on("data", (data) => { stderr += data; });
    child.once("exit", (code) => {
      clearTimeout(timeout);
      resolve({ code, stderr });
    });
  });
}

(async () => {
  try {
    await listen(echo);
    bridge = spawn(process.execPath, [bridgePath], {
      env: {
        ...process.env,
        PI_INTERCOM_PORT: String(echo.address().port),
        PI_INTERCOM_SOCKET: socketPath,
      },
      stdio: ["ignore", "pipe", "pipe"],
    });
    await waitForBridge(bridge);
    assert.equal(await exchange("ping"), "ping");
    bridge.kill("SIGTERM");
    await new Promise((resolve) => bridge.once("exit", resolve));

    const protectedPath = path.join(dir, "must-not-delete.txt");
    fs.writeFileSync(protectedPath, "keep");
    bridge = spawn(process.execPath, [bridgePath], {
      env: {
        ...process.env,
        PI_INTERCOM_PORT: String(echo.address().port),
        PI_INTERCOM_SOCKET: protectedPath,
      },
      stdio: ["ignore", "pipe", "pipe"],
    });
    const guarded = await waitForExit(bridge);
    assert.notEqual(guarded.code, 0);
    assert.match(guarded.stderr, /Refusing to remove non-socket path/);
    assert.equal(fs.readFileSync(protectedPath, "utf8"), "keep");
    process.stdout.write("lan-bridge tests passed\n");
  } finally {
    bridge?.kill("SIGTERM");
    await new Promise((resolve) => echo.close(resolve));
    fs.rmSync(dir, { recursive: true, force: true });
  }
})().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
