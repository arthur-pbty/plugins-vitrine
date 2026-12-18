// plugins.arthurp.fr : copie des commandes, visionneuse plein écran et bandeau de langue (même comportement que les autres sites).
(() => {
  'use strict';

  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const EN = document.documentElement.lang === 'en';

  // Boutons « Copier » des commandes : cachés sans JS ou sans presse-papiers.
  if (navigator.clipboard) {
    for (const bouton of document.querySelectorAll('.copier')) {
      const libelle = bouton.textContent;
      bouton.hidden = false;
      bouton.addEventListener('click', async () => {
        try {
          await navigator.clipboard.writeText(bouton.parentElement.querySelector('code').textContent);
          bouton.textContent = bouton.dataset.fait;
          setTimeout(() => { bouton.textContent = libelle; }, 1800);
        } catch (_) { /* refusé par le navigateur */ }
      });
    }
  }

  // Visionneuse (celle du portfolio) : la capture en grand, Échap ou clic à côté pour fermer.
  const tuile = document.querySelector('figure.zoom');
  const dialog = document.getElementById('zoom-dialog');
  if (dialog && tuile) {
    const source = tuile.querySelector('img');
    const art = dialog.querySelector('.zoom-art');
    const fermer = dialog.querySelector('.zoom-close');
    let minuterie = null;
    let overflowAvant = '';

    tuile.setAttribute('role', 'button');
    tuile.setAttribute('tabindex', '0');
    tuile.setAttribute('aria-label', `${source.alt} — ${EN ? 'enlarge' : 'agrandir'}`);
    tuile.addEventListener('click', ouvrir);
    tuile.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); ouvrir(); }
    });

    function ouvrir() {
      clearTimeout(minuterie);
      const grand = new Image();
      grand.src = source.currentSrc || source.src;
      grand.alt = source.alt;
      art.replaceChildren(grand);
      dialog.querySelector('.zoom-caption').textContent = source.alt;
      if (dialog.hidden) overflowAvant = document.body.style.overflow;
      document.body.style.overflow = 'hidden';
      dialog.hidden = false;
      dialog.setAttribute('aria-hidden', 'false');
      requestAnimationFrame(() => dialog.classList.add('is-open'));
      fermer.focus({ preventScroll: true });
    }

    function fermerVisionneuse() {
      dialog.classList.remove('is-open');
      dialog.setAttribute('aria-hidden', 'true');
      document.body.style.overflow = overflowAvant;
      minuterie = setTimeout(() => {
        dialog.hidden = true;
        art.replaceChildren();
        tuile.focus({ preventScroll: true });
      }, reduceMotion ? 0 : 285);
    }

    fermer.addEventListener('click', fermerVisionneuse);
    dialog.querySelector('.zoom-backdrop').addEventListener('click', fermerVisionneuse);
    document.addEventListener('keydown', (e) => {
      if (dialog.hidden) return;
      if (e.key === 'Escape') { e.preventDefault(); fermerVisionneuse(); }
      if (e.key === 'Tab') { e.preventDefault(); fermer.focus(); } // seule commande de la visionneuse
    });
  }

  const hint = document.querySelector('[data-lang-hint]');
  if (hint) {
    const KEY = 'lang-hint-dismissed';
    let dismissed = false;
    try { dismissed = localStorage.getItem(KEY) === '1'; } catch (_) { /* stockage indisponible */ }
    const preferred = ((navigator.languages && navigator.languages[0]) || navigator.language || '').toLowerCase();
    const target = hint.dataset.langHint;
    const wants = target === 'fr' ? preferred.startsWith('fr') : preferred !== '' && !preferred.startsWith('fr');
    if (wants && !dismissed) {
      hint.hidden = false;
      hint.querySelector('button').addEventListener('click', () => {
        hint.hidden = true;
        try { localStorage.setItem(KEY, '1'); } catch (_) { /* stockage indisponible */ }
      });
    }
  }
})();
