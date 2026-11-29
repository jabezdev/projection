import { test, expect } from 'bun:test';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:net';
import { createInterface } from 'node:readline';

const launcher = new URL('./dev.mjs', import.meta.url).href;

async function fixture(fail) {
  const server = `import { createServer } from 'node:net'; createServer().listen(0, '127.0.0.1', function () { console.log(JSON.stringify({ port: this.address().port, pid: process.pid })); });`;
  const parent = `import { spawn } from 'node:child_process'; const child = spawn(process.execPath, ['-e', ${JSON.stringify(server)}], { stdio: ['ignore', 'pipe', 'inherit'] }); child.stdout.on('data', data => { process.stdout.write(data); ${fail ? 'process.exit(17);' : ''} });`;
  const wrapper = `import { supervise } from ${JSON.stringify(launcher)}; process.exitCode = await supervise(process.execPath, ['-e', ${JSON.stringify(parent)}]);`;
  const child = spawn(process.execPath, ['-e', wrapper], { stdio: ['ignore', 'pipe', 'inherit'] });
  const exited = once(child, 'exit');
  const lines = createInterface({ input: child.stdout });
  const [line] = await once(lines, 'line');
  return { child, exited, port: JSON.parse(line).port };
}

async function portIsFree(port) {
  const server = createServer();
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(port, '127.0.0.1', resolve); });
  await new Promise(resolve => server.close(resolve));
}

const unixTest = process.platform === 'win32' ? test.skip : test;

unixTest('interrupting dev also stops its nested server and releases the port', async () => {
  const { child, exited, port } = await fixture(false);
  child.kill('SIGINT');
  const [code] = await exited;
  expect(code).toBe(130);
  await portIsFree(port);
}, 10000);

unixTest('a failed dev command preserves its exit code and cleans up descendants', async () => {
  const { exited, port } = await fixture(true);
  const [code] = await exited;
  expect(code).toBe(17);
  await portIsFree(port);
}, 10000);
