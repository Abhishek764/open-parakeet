import { lazy, Suspense, useEffect, useState } from 'react';
import Magnetic from '../ui/Magnetic.jsx';
import HoloMosaic from '../ui/HoloMosaic.jsx';
import SplitWords from '../ui/SplitWords.jsx';
import { DownloadGlyph } from '../ui/icons.jsx';
import { hasWebGL, prefersReducedMotion } from '../ui/hooks.js';
import { DOWNLOADS, asset } from '../content.js';

const HeroScene = lazy(() => import('../three/HeroScene.jsx'));

export default function Hero() {
  const [gl, setGl] = useState(false);
  const [ready, setReady] = useState(false);
  const [still, setStill] = useState(false);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setStill(prefersReducedMotion());
    setGl(hasWebGL());
  }, []);

  return (
    <section className="hero" id="top" data-enter aria-labelledby="hero-h">
      <div className="hero__bg" aria-hidden="true">
        <HoloMosaic metalColor="#ffffff" color="#000000" filterSize={1.35} gap={0.05} tileSize={0.7} speed={1.65} />
      </div>
      <div className="container wrap split2 hero__grid">
        <div className="hero__text">
          <h1 id="hero-h">
            <SplitWords text="Interview copilot for Windows" />
          </h1>
          <p className="hero__lead">Answers interview questions through your own Claude Code or Codex login.</p>
          <div className="hero__actions">
            <Magnetic className="btn btn--primary btn--dl" href={DOWNLOADS.x64}>
              <DownloadGlyph />
              <span className="btn__stack">
                <span>Download for x64</span>
                <small>Intel and AMD PCs</small>
              </span>
            </Magnetic>
            <Magnetic className="btn btn--ghost btn--dl" href={DOWNLOADS.arm64}>
              <DownloadGlyph />
              <span className="btn__stack">
                <span>Download for ARM64</span>
                <small>Snapdragon PCs</small>
              </span>
            </Magnetic>
          </div>
        </div>
        <div className={`hero__stage${ready && !failed ? ' is-ready' : ''}`}>
          <img
            className="hero__still"
            src={asset('img/overlay.png')}
            width="875"
            height="795"
            alt="The Open Parakeet overlay answering an interview question with a streamed answer and code"
          />
          {gl ? (
            <Suspense fallback={null}>
              <HeroScene still={still} onReady={() => setReady(true)} onLost={() => setFailed(true)} />
            </Suspense>
          ) : null}
        </div>
      </div>
    </section>
  );
}
