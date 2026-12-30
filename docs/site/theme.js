// Apply the stored choice before the stylesheet paints, including on the guides.
(() => {
    const root = document.documentElement;
    const system = matchMedia('(prefers-color-scheme: dark)');
    const key = 'pinit-theme';
    const meta = document.querySelector('meta[name="theme-color"]');
    const lightColor = meta.content;
    let choice;
    try { choice = localStorage.getItem(key); } catch { /* Storage can be disabled. */ }

    function applyTheme() {
        const dark = choice === 'dark' || (choice !== 'light' && system.matches);
        root.dataset.theme = dark ? 'dark' : 'light';
        meta.content = dark ? '#081425' : lightColor;
        document.getElementById('theme')?.setAttribute('aria-pressed', String(dark));
        document.querySelectorAll('.app-shot source, .camp source').forEach(source => {
            source.media = dark ? 'all' : 'not all';
        });
    }

    applyTheme();
    system.addEventListener('change', applyTheme);
    window.addEventListener('storage', event => {
        if (event.key === key || event.key === null) {
            choice = event.newValue;
            applyTheme();
        }
    });
    function toggleTheme() {
        choice = root.dataset.theme === 'dark' ? 'light' : 'dark';
        try { localStorage.setItem(key, choice); } catch { /* Keep the current page usable. */ }
        if (document.startViewTransition && matchMedia('(prefers-reduced-motion: no-preference)').matches) {
            const transition = document.startViewTransition(applyTheme);
            // Navigation or a second click may skip the animation. The theme still applies.
            transition.ready.catch(() => {});
        } else {
            applyTheme();
        }
    }

    document.addEventListener('DOMContentLoaded', () => {
        applyTheme();
        document.querySelectorAll('#theme, .camp-theme').forEach(toggle => {
            toggle.hidden = false;
            toggle.addEventListener('click', toggleTheme);
        });
    });
})();
