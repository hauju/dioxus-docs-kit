window.tocCleanup?.();
const headings = ids.map(id => document.getElementById(id)).filter(Boolean);
const links = new Map(Array.from(document.querySelectorAll('[data-toc-link]'),
    link => [link.dataset.tocLink, link]));
let current;
function update() {
    // Headings are in document order. Only read layout for O(log n) elements.
    let low = 0, high = headings.length;
    while (low < high) {
        const mid = (low + high) >>> 1;
        if (headings[mid].getBoundingClientRect().top <= offset + 1) low = mid + 1;
        else high = mid;
    }
    const next = links.get(headings[low - 1]?.id);
    if (next === current) return;
    current?.classList.replace('toc-active', 'toc-inactive');
    current?.removeAttribute('aria-current');
    next?.classList.replace('toc-inactive', 'toc-active');
    next?.setAttribute('aria-current', 'location');
    current = next;
}
const offset = headings.length ? parseFloat(getComputedStyle(headings[0]).scrollMarginTop) || 0 : 0;
const observer = new IntersectionObserver(update, { rootMargin: '-' + offset + 'px 0px 0px' });
headings.forEach(heading => observer.observe(heading));
// A jump between two long sections can skip every observed heading.
window.addEventListener('scrollend', update);
update();
window.tocCleanup = () => {
    observer.disconnect();
    window.removeEventListener('scrollend', update);
    window.tocCleanup = null;
};
