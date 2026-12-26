/**
 * The language panel's engine, off the page's thread (DJ, 16 Oct 2026: "It
 * keeps freezing and pausing a lot, especially when I do any changes to the
 * actual languages"). Deriving a selected language can take seconds when its
 * family changed; here it no longer stops the chart, the dragging or the
 * typing. js/panel.js asks with { key, langId, presentYear, view, doc? } (the
 * chart only when it changed) and gets back { key, langId, html }.
 */

// The imports load the Rust engine, which takes a moment, and a message that arrives meanwhile would be lost: they
// are held until the handler below is set.
const held = [];
self.onmessage = (e) => held.push(e);
const [{ loadLangConfigs }, { setRustWanted }, { langSectionsHtml, langViewState, preloadScripts, forgetPanelScripts }, { buildModel }, { loadColonies }] = await Promise.all([
    import('./lang-project.js'), import('./rust-project.js'), import('./lang-panel.js'), import('./model.js'), import('./colonies.js'),
]);

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
let configs = null;
let model = null;
const queue = [];
let busy = false;

self.onmessage = (e) => {
    const msg = e.data;
    if (msg.forgetScripts) { forgetPanelScripts(); return; }   // a save rewrote data/scripts.json (js/panel.js)
    if ('rust' in msg) setRustWanted(msg.rust);   // the page's choice of engine (js/rust-project.js)
    if (msg.doc) { model = buildModel(msg.doc); model.rev = msg.rev; }   // a new chart: later asks use it (its revision: Rust's stores)
    // only the newest ask for a language matters: drop older ones still waiting
    for (let i = queue.length - 1; i >= 0; i--) if (queue[i].langId === msg.langId) queue.splice(i, 1);
    queue.push({ ...msg, model });
    pump();
};

async function pump() {
    if (busy) return;
    busy = true;
    try {
        configs ??= loadLangConfigs();
        await configs;
        await preloadScripts();   // the sample sentence in the language's own script (lang-panel.js scriptPreview)
        await loadColonies();     // the colonies on the maps, for the colonial varieties (lang-panel.js colonialHtml)
        while (queue.length) {
            const { key, langId, presentYear, view, model: m } = queue.pop();   // the newest first
            queue.length = 0;                                                    // the rest are stale
            Object.assign(langViewState(), view);
            const lang = m?.byId.get(langId);
            let html = '';
            try {
                html = lang ? langSectionsHtml(m, lang, presentYear) : '';
            } catch (err) {
                html = `<div class="panel-section"><h3>Language</h3><div class="hint">Engine error: ${esc(err.message)}</div></div>`;
            }
            self.postMessage({ key, langId, html });
        }
    } finally {
        busy = false;
    }
}

held.splice(0).forEach((e) => self.onmessage(e));
