/**
 * One background worker of js/rust-warm.js: opens languages in the side panel's own way (lang-panel.js, every section
 * open), so that everything a panel reads is worked out by the Rust engine and kept in the finished-state store
 * (js/rust-project.js, server.js rustStateApi). It shows nothing; the page hands it one language at a time.
 *
 * In:  { doc, rev, presentYear } (a new chart), then { id } for each language, or { stop: true }.
 * Out: { ready: true } once loaded, then { id, ms, error? } for each language opened.
 */

// The imports load the Rust engine, which takes a moment, and a message that arrives meanwhile would be lost: they
// are held until the handler below is set.
const held = [];
self.onmessage = (e) => held.push(e);
const [{ loadLangConfigs }, { setRustWanted, rustReady }, { langSectionsHtml, langViewState, preloadScripts }, { buildModel }, { loadColonies }] = await Promise.all([
    import('./lang-project.js'), import('./rust-project.js'), import('./lang-panel.js'), import('./model.js'), import('./colonies.js'),
]);

// every section a panel can show, open, so whatever a panel reads is kept
const SECTIONS = ['phonology', 'lexicon', 'changes', 'character', 'colonial', 'compare', 'contact', 'doublets', 'grammar', 'names', 'register', 'sayings', 'syntax', 'vowelspace'];

setRustWanted(true);
let model = null, presentYear = null;
const loaded = (async () => {
    await loadLangConfigs();
    await preloadScripts();
    await loadColonies();
})();

self.onmessage = async (e) => {
    const msg = e.data;
    if (msg.stop) { self.close(); return; }
    if (msg.doc) {
        model = buildModel(msg.doc);
        model.rev = msg.rev;
        presentYear = msg.presentYear;
        await loaded;
        // without the Rust engine there is nothing to keep
        self.postMessage({ ready: rustReady() });
        return;
    }
    if (msg.id) {
        await loaded;
        Object.assign(langViewState(), { open: new Set(SECTIONS) });
        const t0 = performance.now();
        let error = null;
        try {
            const lang = model?.byId.get(msg.id);
            if (lang) langSectionsHtml(model, lang, presentYear);
        } catch (err) { error = String(err?.message || err); }
        self.postMessage({ id: msg.id, ms: Math.round(performance.now() - t0), error });
    }
};

held.splice(0).forEach((e) => self.onmessage(e));
