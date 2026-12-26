/**
 * Run code in the browser's own V8 (headless Edge, else Chrome) on a page of this repo, and get its answer back.
 * Zero dependencies: a static server on a free port, the browser's DevTools protocol over Node's own WebSocket.
 * The math checks use it, because the app runs in Edge/Chrome and their V8 is not Node's (engine/README.md).
 *
 *   import { inBrowser } from './browser-eval.mjs';
 *   const { result, browser } = await inBrowser(async () => Math.pow(2, 0.3));    // or a string of JS
 */
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm' };
const BROWSERS = [
    'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
    'C:/Program Files/Google/Chrome/Application/chrome.exe', '/usr/bin/microsoft-edge', '/usr/bin/google-chrome', '/usr/bin/chromium',
];

/** The browser to use: `which` ('edge' | 'chrome' | a path), else the first found. */
export function findBrowser(which) {
    if (which && fs.existsSync(which)) return which;
    const list = which ? BROWSERS.filter((b) => b.toLowerCase().includes(which === 'edge' ? 'msedge' : which)) : BROWSERS;
    return list.find((p) => fs.existsSync(p)) || null;
}

function serve() {
    const server = http.createServer((req, res) => {
        const rel = decodeURIComponent(new URL(req.url, 'http://x').pathname);
        if (rel === '/') { res.writeHead(200, { 'content-type': 'text/html' }); res.end('<!doctype html><meta charset="utf-8"><title>eval</title>'); return; }
        const file = path.join(root, rel);
        if (!file.startsWith(root) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) { res.writeHead(404); res.end(); return; }
        res.writeHead(200, { 'content-type': TYPES[path.extname(file)] || 'application/octet-stream' });
        fs.createReadStream(file).pipe(res);
    });
    return new Promise((ok) => server.listen(0, '127.0.0.1', () => ok(server)));
}

async function waitFor(fn, ms = 20000) {
    const end = Date.now() + ms;
    for (;;) {
        const v = await fn().catch(() => null);
        if (v) return v;
        if (Date.now() > end) throw new Error('browser did not start');
        await new Promise((r) => setTimeout(r, 100));
    }
}

/**
 * Evaluate `code` (a function, called with no arguments, or an expression string; may return a promise) in a page
 * served from the repo root, so `await import('/js/...')` and `fetch('/target/...')` work. Returns
 * `{result, browser}` (the browser's user agent).
 */
export async function inBrowser(code, { which, timeout = 600000 } = {}) {
    const exe = findBrowser(which);
    if (!exe) throw new Error('no Edge or Chrome found');
    const server = await serve();
    const port = server.address().port;
    const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'andah-browser-'));
    const proc = spawn(exe, ['--headless', '--disable-gpu', '--no-first-run', '--no-default-browser-check', `--user-data-dir=${profile}`,
        '--remote-debugging-port=0', `http://127.0.0.1:${port}/`], { stdio: 'ignore' });
    try {
        const portFile = path.join(profile, 'DevToolsActivePort');
        const devPort = await waitFor(async () => fs.existsSync(portFile) && fs.readFileSync(portFile, 'utf8').split('\n')[0].trim());
        const page = await waitFor(async () => {
            const list = await (await fetch(`http://127.0.0.1:${devPort}/json/list`)).json();
            return list.find((t) => t.type === 'page' && t.url.startsWith(`http://127.0.0.1:${port}`));
        });
        const ws = new WebSocket(page.webSocketDebuggerUrl);
        await new Promise((ok, bad) => { ws.onopen = ok; ws.onerror = bad; });
        let id = 0;
        const pending = new Map();
        ws.onmessage = (m) => { const d = JSON.parse(m.data); if (pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); } };
        const send = (method, params) => new Promise((ok) => { const i = ++id; pending.set(i, ok); ws.send(JSON.stringify({ id: i, method, params })); });
        await waitFor(async () => (await send('Runtime.evaluate', { expression: `location.origin === 'http://127.0.0.1:${port}' && document.readyState === 'complete'`, returnByValue: true })).result?.result?.value);
        const expr = typeof code === 'function' ? `(${code.toString()})()` : code;
        const r = await Promise.race([
            send('Runtime.evaluate', { expression: `(async () => JSON.stringify(await ${expr}))()`, awaitPromise: true, returnByValue: true }),
            new Promise((_, bad) => setTimeout(() => bad(new Error('browser timed out')), timeout).unref()),
        ]);
        const ua = await send('Runtime.evaluate', { expression: 'navigator.userAgent', returnByValue: true });
        ws.close();
        if (r.result?.exceptionDetails) throw new Error(`in the browser: ${r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text}`);
        return { result: JSON.parse(r.result.result.value ?? 'null'), browser: ua.result.result.value };
    } finally {
        // the browser's own helper processes too (only this browser's tree), else they keep Node alive
        if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(proc.pid), '/T', '/F'], { stdio: 'ignore' }); else proc.kill();
        server.closeAllConnections();
        server.close();
        await new Promise((r) => setTimeout(r, 300));
        try { fs.rmSync(profile, { recursive: true, force: true }); } catch { /* the browser may hold it a moment */ }
    }
}
