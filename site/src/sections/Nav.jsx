import { useEffect, useState } from 'react';
import Logo from '../ui/Logo.jsx';
import { GitHubGlyph } from '../ui/icons.jsx';
import { NAV, REPO } from '../content.js';

export default function Nav() {
  const [scrolled, setScrolled] = useState(false);
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 24);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    document.documentElement.classList.toggle('menu-open', open);
    if (!open) return undefined;
    const onKey = (e) => e.key === 'Escape' && setOpen(false);
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open]);

  const close = () => setOpen(false);

  return (
    <header className={`nav${scrolled ? ' is-scrolled' : ''}${open ? ' is-open' : ''}`}>
      <div className="container wrap nav__bar">
        <a className="skip" href="#main">Skip to content</a>
        <a className="brand" href="#top" onClick={close}>
          <Logo size={30} />
          <span>Open Parakeet</span>
        </a>
        <nav className="nav__links" id="site-menu" aria-label="Main">
          {NAV.map((l) => (
            <a key={l.href} className="nav__link" href={l.href} onClick={close}>
              {l.label}
            </a>
          ))}
          <a className="nav__link nav__link--gh" href={REPO} onClick={close}>
            <GitHubGlyph />
            GitHub
          </a>
        </nav>
        <a className="btn btn--primary btn--small nav__cta" href="#download">
          Download
        </a>
        <button
          className="nav__toggle"
          type="button"
          aria-expanded={open}
          aria-controls="site-menu"
          aria-label={open ? 'Close menu' : 'Open menu'}
          onClick={() => setOpen((v) => !v)}
        >
          <span />
          <span />
        </button>
      </div>
    </header>
  );
}
