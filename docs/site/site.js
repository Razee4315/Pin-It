'use strict';

// The two windows are a local demo. The page never captures system shortcuts.
const demo = document.getElementById('demo');
const pin = demo.querySelector('.pin');
const keys = document.querySelector('.demo-keys');
const controls = demo.querySelector('.demo-controls');
const opacity = document.getElementById('opacity');
const percent = controls.querySelector('output');
const through = document.getElementById('through');
const status = document.getElementById('status');
let previousOpacity;

function updateOpacity() {
    percent.value = opacity.value + '%';
    opacity.setAttribute('aria-valuetext', percent.value);
    demo.style.setProperty('--opacity', opacity.valueAsNumber / 100);
    demo.classList.toggle('show-targets', demo.classList.contains('click-through') && opacity.valueAsNumber <= 60);
}

function setThrough(enabled) {
    through.setAttribute('aria-checked', String(enabled));
    demo.classList.toggle('click-through', enabled);
    // Reveal the boxes behind the photo, then restore the visitor's setting
    // unless they have since adjusted the slider themselves.
    if (enabled && opacity.valueAsNumber > 35) {
        previousOpacity = opacity.value;
        opacity.value = '30';
    } else if (!enabled && previousOpacity !== undefined) {
        opacity.value = previousOpacity;
        previousOpacity = undefined;
    }
    updateOpacity();
}

function togglePin() {
    const pinned = demo.dataset.pinned !== 'true';
    demo.dataset.pinned = String(pinned);
    keys.setAttribute('aria-pressed', String(pinned));
    controls.hidden = !pinned;
    if (!pinned) {
        opacity.value = '100';
        previousOpacity = undefined;
        setThrough(false);
    }
    status.textContent = pinned ? 'Photo pinned above Notes.' : 'Photo unpinned. Notes is now in front.';
}
pin.addEventListener('click', togglePin);
keys.addEventListener('click', togglePin);

through.addEventListener('click', () => {
    const enabled = through.getAttribute('aria-checked') !== 'true';
    setThrough(enabled);
    status.textContent = enabled
        ? 'Click through the photo to check items in Notes.'
        : 'The photo now receives clicks.';
});

opacity.addEventListener('input', () => {
    previousOpacity = undefined;
    updateOpacity();
});
updateOpacity();
pin.disabled = false;
keys.disabled = false;
keys.title = 'Try the shortcut on the photo';
controls.hidden = false;

// Support both incoming deep links and clicking the link again after closing its answer.
function showAnswer(hash) {
    const answer = document.getElementById(hash.slice(1));
    if (answer instanceof HTMLDetailsElement) answer.open = true;
}
showAnswer(location.hash);
window.addEventListener('hashchange', () => showAnswer(location.hash));
document.querySelectorAll('a[href^="#"]').forEach(link => {
    link.addEventListener('click', () => showAnswer(link.hash));
});
