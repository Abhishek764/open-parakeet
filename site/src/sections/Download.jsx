import { lazy, Suspense, useEffect, useRef, useState } from 'react';
import Magnetic from '../ui/Magnetic.jsx';
import Logo from '../ui/Logo.jsx';
import { DownloadGlyph } from '../ui/icons.jsx';
import { hasWebGL, prefersReducedMotion, useInView } from '../ui/hooks.js';
import { DOWNLOADS, VERSION, REPO } from '../content.js';

const LogoScene = lazy(() => import('../three/LogoScene.jsx'));

export default function Download() {
  const stage = useRef(null);
  const near = useInView(stage, '400px');
  const [gl, setGl] = useState(false);
  const [still, setStill] = useState(false);
  const [ready, setReady] = useState(false);
  const [seen, setSeen] = useState(false);
  const [failed, setFailed] = useState(false);

  // mount the scene the first time it nears the screen, then only pause it when it leaves
  useEffect(() => {
    if (near) setSeen(true);
  }, [near]);

  useEffect(() => {
    setGl(hasWebGL());
    setStill(prefersReducedMotion());
  }, []);

  return (
    <div className="closing__cta download" id="download">
      <div className="container wrap split2 download__grid">
        <div className="download__text">
          <h2 id="download-h">Download Open Parakeet for Windows</h2>
          <p className="lead">Version {VERSION}, one .exe in a zip. Windows 10 version 2004 or newer, with Claude Code or Codex signed in.</p>
          <div className="download__picks">
            <Magnetic className="btn pick pick--primary" href={DOWNLOADS.x64} strength={0.12}>
              <span className="pick__arch">x64</span>
              <span className="pick__for">Intel and AMD PCs, most laptops and desktops</span>
              <span className="pick__go">
                <DownloadGlyph />
                open-parakeet-windows-x64.zip
              </span>
            </Magnetic>
            <Magnetic className="btn pick" href={DOWNLOADS.arm64} strength={0.12}>
              <span className="pick__arch">ARM64</span>
              <span className="pick__for">Snapdragon laptops and Copilot+ PCs</span>
              <span className="pick__go">
                <DownloadGlyph />
                open-parakeet-windows-arm64.zip
              </span>
            </Magnetic>
          </div>
          <p className="download__note">
            Windows SmartScreen asks before the first run because the .exe is not signed yet: choose More info, then Run anyway. Or{' '}
            <a className="link" href={`${REPO}/releases`}>
              see every release
            </a>
            .
          </p>
        </div>
        <div ref={stage} className={`download__stage${ready && !failed ? ' is-ready' : ''}`}>
          <Logo className="download__still" size={320} />
          {gl && seen ? (
            <Suspense fallback={null}>
              <LogoScene still={still} active={near} onReady={() => setReady(true)} onLost={() => setFailed(true)} />
            </Suspense>
          ) : null}
        </div>
      </div>
    </div>
  );
}
