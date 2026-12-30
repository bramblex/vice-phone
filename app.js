const LANG_KEY = 'vice-language';

function setLang(lang) {
  const next = lang === 'en' ? 'en' : 'zh-CN';
  document.documentElement.lang = next;
  document.title = next === 'en' ? 'Vice Phone · 1.0 RC1 for GTA VI' : 'Vice Phone · 1.0 RC1';
  document.querySelectorAll('[data-alt-zh]').forEach((el) => {
    el.alt = next === 'en' ? el.dataset.altEn : el.dataset.altZh;
  });
  try { localStorage.setItem(LANG_KEY, next); } catch {}
}

setLang(document.documentElement.lang);

const langBtn = document.getElementById('lang');
if (langBtn) {
  langBtn.addEventListener('click', () => {
    setLang(document.documentElement.lang === 'en' ? 'zh-CN' : 'en');
  });
}

// Mobile menu drawer
const menuBtn = document.getElementById('menuBtn');
const mobileNav = document.getElementById('mobileNav');
if (menuBtn && mobileNav) {
  const toggleMenu = (open) => {
    mobileNav.hidden = !open;
    menuBtn.setAttribute('aria-expanded', String(open));
  };
  menuBtn.addEventListener('click', () => toggleMenu(mobileNav.hidden));
  mobileNav.querySelectorAll('a').forEach((link) => {
    link.addEventListener('click', () => toggleMenu(false));
  });
}

// Native <-> Vice Phone live comparison
const compareCard = document.getElementById('compareCard');
const compareRange = document.getElementById('compareRange');
const swapBtns = Array.from(document.querySelectorAll('[data-swap]'));

function setSplit(val) {
  const clamped = Math.max(0, Math.min(100, Number(val)));
  if (compareCard) compareCard.style.setProperty('--split', `${clamped}%`);
  if (compareRange && Number(compareRange.value) !== clamped) compareRange.value = String(clamped);
  swapBtns.forEach((btn) => {
    const active = (Number(btn.dataset.swap) === 0 && clamped < 50) || (Number(btn.dataset.swap) === 100 && clamped >= 50);
    btn.classList.toggle('is-active', active);
    btn.setAttribute('aria-pressed', String(active));
  });
}

if (compareRange) {
  compareRange.addEventListener('input', (e) => setSplit(e.target.value));
}
swapBtns.forEach((btn) => {
  btn.addEventListener('click', () => setSplit(btn.dataset.swap));
});

// Demo video & chapter rail
const video = document.getElementById('demoVideo');
const chapterBtns = Array.from(document.querySelectorAll('[data-time]'));
if (video && chapterBtns.length) {
  const times = chapterBtns.map((b) => Number(b.dataset.time));

  function highlightChapter(sec) {
    let idx = 0;
    for (let i = 0; i < times.length; i++) {
      if (sec >= times[i] - 0.15) idx = i;
    }
    chapterBtns.forEach((b, i) => b.classList.toggle('is-active', i === idx));
  }

  chapterBtns.forEach((btn) => {
    btn.addEventListener('click', () => {
      const target = Number(btn.dataset.time);
      video.muted = true;
      video.currentTime = target;
      highlightChapter(target);
      video.scrollIntoView({ behavior: 'smooth', block: 'center' });
      video.play().catch(() => video.focus());
    });
  });

  video.addEventListener('timeupdate', () => highlightChapter(video.currentTime));
  video.addEventListener('volumechange', () => { if (!video.muted) video.muted = true; });
}

// Overlay bento toggle (Alert <-> Lyrics)
const overlayHeroImg = document.getElementById('overlayHeroImg');
const overlayBtns = Array.from(document.querySelectorAll('[data-overlay-src]'));
overlayBtns.forEach((btn) => {
  btn.addEventListener('click', () => {
    overlayBtns.forEach((b) => b.classList.toggle('is-active', b === btn));
    if (overlayHeroImg) {
      overlayHeroImg.src = btn.dataset.overlaySrc;
      const trigger = overlayHeroImg.closest('[data-lightbox]');
      if (trigger) {
        trigger.dataset.lightbox = btn.dataset.overlaySrc;
        trigger.dataset.capZh = btn.dataset.capZh || '';
        trigger.dataset.capEn = btn.dataset.capEn || '';
      }
    }
  });
});

// Desktop companion tabs
const toolTabs = Array.from(document.querySelectorAll('[data-tool]'));
const toolPanels = Array.from(document.querySelectorAll('[data-tool-panel]'));
toolTabs.forEach((tab) => {
  tab.addEventListener('click', () => {
    const target = tab.dataset.tool;
    toolTabs.forEach((t) => {
      const active = t === tab;
      t.classList.toggle('is-active', active);
      t.setAttribute('aria-selected', String(active));
    });
    toolPanels.forEach((panel) => {
      const active = panel.dataset.toolPanel === target;
      panel.classList.toggle('is-active', active);
      panel.hidden = !active;
    });
  });
});

// App catalog filter
const filterBtns = Array.from(document.querySelectorAll('[data-filter]'));
const appCards = Array.from(document.querySelectorAll('.app-card[data-runtime]'));
filterBtns.forEach((btn) => {
  btn.addEventListener('click', () => {
    const mode = btn.dataset.filter;
    filterBtns.forEach((b) => b.classList.toggle('is-active', b === btn));
    appCards.forEach((card) => {
      card.hidden = mode !== 'all' && card.dataset.runtime !== mode;
    });
  });
});

// Lightbox modal
const lightbox = document.getElementById('lightbox');
const lbImg = document.getElementById('lbImg');
const lbCap = document.getElementById('lbCap');
const lbClose = document.getElementById('lbClose');

if (lightbox && lbImg && lbCap) {
  document.querySelectorAll('[data-lightbox]').forEach((trigger) => {
    trigger.addEventListener('click', () => {
      const isEn = document.documentElement.lang === 'en';
      lbImg.src = trigger.dataset.lightbox;
      lbCap.textContent = (isEn ? trigger.dataset.capEn : trigger.dataset.capZh) || '';
      lbImg.alt = lbCap.textContent;
      if (typeof lightbox.showModal === 'function') lightbox.showModal();
    });
  });
  if (lbClose) lbClose.addEventListener('click', () => lightbox.close());
  lightbox.addEventListener('click', (e) => {
    if (e.target === lightbox) lightbox.close();
  });
}
