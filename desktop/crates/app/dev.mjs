import { spawn } from 'node:child_process';

// Tauri starts Vite and Cargo below its CLI process. Give that whole tree its
// own process group so an interrupted Bun script cannot leave a server behind.
export async function supervise(command, args, options = {}) {
  const grouped = process.platform !== 'win32';
  const child = spawn(command, args, { ...options, stdio: 'inherit', detached: grouped });
  let interrupted;
  let force;
  const signalTree = signal => {
    if (!child.pid) return;
    try {
      if (grouped) process.kill(-child.pid, signal);
      else child.kill(signal);
    } catch (error) { if (error.code !== 'ESRCH') throw error; }
  };
  const interrupt = signal => {
    interrupted ??= signal === 'SIGINT' ? 130 : 143;
    signalTree(signal);
    force ??= setTimeout(() => signalTree('SIGKILL'), 2000);
  };
  const onInterrupt = () => interrupt('SIGINT');
  const onTerminate = () => interrupt('SIGTERM');
  process.on('SIGINT', onInterrupt);
  process.on('SIGTERM', onTerminate);
  try {
    return await new Promise((resolve, reject) => {
      child.once('error', reject);
      child.once('exit', async (code, signal) => {
        clearTimeout(force);
        if (grouped) {
          signalTree('SIGTERM');
          // Give descendants time to close sockets before the launcher exits.
          await new Promise(done => setTimeout(done, 200));
          signalTree('SIGKILL');
        } else if (child.pid) {
          await new Promise(done => {
            const cleanup = spawn('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
            cleanup.once('error', done);
            cleanup.once('exit', done);
          });
        }
        resolve(interrupted ?? code ?? (signal === 'SIGINT' ? 130 : 1));
      });
    });
  } finally {
    clearTimeout(force);
    process.off('SIGINT', onInterrupt);
    process.off('SIGTERM', onTerminate);
  }
}

if (import.meta.main) {
  process.exitCode = await supervise(process.execPath, ['tauri', 'dev', ...process.argv.slice(2)], {
    cwd: import.meta.dirname,
    env: { ...process.env, ...(process.platform === 'linux' ? { GDK_BACKEND: process.env.GDK_BACKEND || 'x11' } : {}) },
  });
}
