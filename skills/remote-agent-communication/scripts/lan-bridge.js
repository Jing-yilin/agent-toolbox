#!/usr/bin/env node

const fs = require("node:fs");
const net = require("node:net");

const socketPath =
	process.env.PI_INTERCOM_SOCKET ||
	`${process.env.HOME}/.pi/agent/intercom/broker.sock`;
const port = Number(process.env.PI_INTERCOM_PORT || 47321);

if (!Number.isInteger(port) || port < 1 || port > 65535) {
	throw new Error(`Invalid PI_INTERCOM_PORT: ${process.env.PI_INTERCOM_PORT}`);
}

try {
	const existing = fs.lstatSync(socketPath);
	if (!existing.isSocket()) {
		throw new Error(`Refusing to remove non-socket path: ${socketPath}`);
	}
	fs.unlinkSync(socketPath);
} catch (error) {
	if (error.code !== "ENOENT") throw error;
}

const server = net.createServer((local) => {
	const tunnel = net.connect(port, "127.0.0.1");
	local.pipe(tunnel).pipe(local);

	const close = () => {
		local.destroy();
		tunnel.destroy();
	};
	local.on("error", close);
	tunnel.on("error", close);
});

server.listen(socketPath, () => {
	fs.chmodSync(socketPath, 0o700);
	process.stdout.write(`bridge ready: ${socketPath} -> 127.0.0.1:${port}\n`);
});

function shutdown() {
	server.close(() => {
		try {
			fs.unlinkSync(socketPath);
		} catch {}
		process.exit(0);
	});
}

process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
