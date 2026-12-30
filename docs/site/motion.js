'use strict';

(() => {
    const root = document.documentElement;
    const header = document.querySelector('.site-header');
    const menu = header.querySelector('.sections');
    const hero = document.querySelector('.hero');
    const demo = document.querySelector('.desktop');
    const features = document.querySelector('.features');
    const van = document.querySelector('.camper');
    const tracks = [...document.querySelectorAll('.pathway path')];
    const camp = document.querySelector('.camp');
    const landscape = camp.querySelector('img');
    const footer = document.querySelector('.colophon');
    const motion = matchMedia('(prefers-reduced-motion: no-preference)');
    const mouse = matchMedia('(hover: hover) and (pointer: fine)');
    const anchors = [...menu.querySelectorAll('a[href^="#"]')].map(link => ({
        link, section: document.querySelector(link.hash)
    }));
    let route = [];
    let frame = 0;
    let current;
    let pointed;

    // The same line follows the keyboard, pointer and current section.
    function marker() {
        const link = pointed || current;
        menu.classList.toggle('has-marker', Boolean(link));
        if (!link) return;
        menu.style.setProperty('--mark-x', link.offsetLeft + 'px');
        menu.style.setProperty('--mark-y', link.offsetTop + link.offsetHeight - 3 + 'px');
        menu.style.setProperty('--mark-width', link.offsetWidth + 'px');
    }

    function highlight(event) {
        pointed = event.target.closest('a');
        marker();
    }

    function restore() {
        pointed = null;
        marker();
    }

    menu.addEventListener('pointerover', highlight);
    menu.addEventListener('focusin', highlight);
    menu.addEventListener('pointerleave', restore);
    menu.addEventListener('focusout', restore);

    function resize() {
        const rem = parseFloat(getComputedStyle(root).fontSize);
        // Two-row navigation and short screens need all the space for content.
        root.classList.toggle('has-dock', innerWidth > 48 * rem && innerHeight > 34 * rem);
        marker();
        if (van) {
            const origin = features.getBoundingClientRect();
            route = tracks.filter(path => path.ownerSVGElement.clientWidth).map(path => {
                const svg = path.ownerSVGElement;
                const box = svg.getBoundingClientRect();
                return {
                    path, length: path.getTotalLength(),
                    x: box.left - origin.left, y: box.top - origin.top,
                    sx: box.width / svg.viewBox.baseVal.width,
                    sy: box.height / svg.viewBox.baseVal.height
                };
            });
        }
        schedule();
    }

    const clamp = n => Math.min(1, Math.max(0, n));
    const offset = n => n.toFixed(2) + 'px';

    // Follow the painted road in both directions. The gap is the click-through icon.
    function travel(progress) {
        if (!route.length) return;
        const position = progress * route.length;
        const index = Math.min(Math.floor(position), route.length - 1);
        const { path, length, x, y, sx, sy } = route[index];
        const distance = (position - index) * length;
        const point = path.getPointAtLength(distance);
        const a = path.getPointAtLength(distance - 3);
        const b = path.getPointAtLength(distance + 3);
        const slope = Math.atan2((b.y - a.y) * sy, (b.x - a.x) * sx);
        const amount = route.length === 1 ? 1 : clamp(Math.abs(1 - position) * 10);
        van.classList.add('on-path');
        van.style.opacity = amount;
        van.style.transform = 'translate(' + offset(x + point.x * sx) + ', ' + offset(y + point.y * sy)
            + ') rotate(' + (slope * .8).toFixed(3) + 'rad) scale(' + (.65 + amount * .35) + ')';
    }

    function render() {
        frame = 0;
        const height = innerHeight;
        const line = Math.min(height * .39, 340);
        const active = anchors.find(({section}) => {
            const box = section.getBoundingClientRect();
            return box.top <= line && box.bottom > line;
        })?.link;
        const intro = hero?.getBoundingClientRect();
        const row = features?.getBoundingClientRect();
        const edge = footer.getBoundingClientRect().bottom;

        header.classList.toggle('raised', scrollY > 26);
        if (active !== current) {
            current?.removeAttribute('aria-current');
            current = active;
            current?.setAttribute('aria-current', 'location');
            marker();
        }
        if (!motion.matches) return;

        if (intro && intro.bottom > 0) {
            const progress = clamp(-intro.top / intro.height);
            hero.style.setProperty('--rise', offset(progress * 38));
        }
        if (row && row.top < height && row.bottom > 0) {
            travel(clamp((height - row.top - 60) / (height * .9)));
        }
        // Background follows normal scrolling more slowly, settling at the bottom.
        const remaining = clamp((edge - height) / height);
        if (remaining < 1) {
            camp.style.setProperty('--drift', offset(-remaining * 46));
            if (remaining < .26 && landscape.naturalWidth) camp.classList.add('lit');
        }
    }

    function schedule() {
        if (!frame) frame = requestAnimationFrame(render);
    }

    window.addEventListener('scroll', schedule, { passive: true });
    window.addEventListener('resize', resize);
    window.addEventListener('pageshow', resize);
    motion.addEventListener('change', resize);
    landscape.addEventListener('load', () => {
        camp.classList.remove('lit');
        schedule();
    });
    if ('ResizeObserver' in window) {
        const observer = new ResizeObserver(resize);
        observer.observe(menu);
        observer.observe(document.body);
    }
    resize();

    if (demo) {
        // Move the two windows in opposite directions. The toolbar stays still.
        hero.addEventListener('pointermove', event => {
            if (!motion.matches || !mouse.matches || event.pointerType !== 'mouse') return;
            if (event.target.closest('button, label, .demo-controls') || innerWidth <= 960) return;
            const box = hero.getBoundingClientRect();
            demo.style.setProperty('--pan-x', offset((event.clientX / box.width - .5) * 13));
            demo.style.setProperty('--pan-y', offset(((event.clientY - box.top) / box.height - .5) * 10));
        });
        hero.addEventListener('pointerleave', () => {
            demo.style.removeProperty('--pan-x');
            demo.style.removeProperty('--pan-y');
        });
    }

    // Decorative light is positioned in the coordinates of both campsite paintings.
    function spark(name, x, y, index) {
        const point = document.createElement('i');
        point.className = name;
        point.style.left = x / 1860 * 100 + '%';
        point.style.top = y / 846 * 100 + '%';
        point.style.setProperty('--n', index);
        camp.append(point);
    }
    [[1072, 566], [1094, 574], [1118, 579], [1143, 581], [1165, 580], [1190, 574], [1212, 565]]
        .forEach(([x, y], index) => spark('bulb', x, y, index));
    [[651, 726], [1305, 652], [840, 690], [309, 657], [1140, 742], [1510, 725], [971, 731]]
        .forEach(([x, y], index) => spark('firefly', x, y, index));

    if ('IntersectionObserver' in window) {
        const entry = new IntersectionObserver(entries => {
            for (const { target, isIntersecting } of entries) {
                if (!isIntersecting) continue;
                if (motion.matches) target.classList.add('arrive');
                entry.unobserve(target);
            }
        });
        const parts = '.features > div, .app-shot, .key-guide, .answers, .reading h2, .download-panel, .footer-grid';
        document.querySelectorAll(parts).forEach(el => entry.observe(el));
    }
})();
