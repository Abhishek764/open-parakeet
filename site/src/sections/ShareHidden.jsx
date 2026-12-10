import { useState } from 'react';
import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { asset } from '../content.js';

// One screen, two views: what you see on your monitor, and what the people on the call
// receive when you share it. Switching to their view lifts the overlay out of the picture.
const VIEWS = [
  { id: 'mine', label: 'Your monitor' },
  { id: 'theirs', label: 'Their screen share' },
];

export default function ShareHidden() {
  const [view, setView] = useState('mine');
  const reduce = useReducedMotion();
  const shared = view === 'theirs';

  return (
    <section className="section share" id="screen-share" aria-labelledby="share-h">
      <div className="container wrap split2 share__grid">
        <div className="share__text">
          <h2 id="share-h">Hidden from screen sharing</h2>
          <p className="lead">
            Turn on one setting and the overlay stays on your monitor but drops out of screen shares and recordings, in Zoom, Google Meet and
            Teams alike.
          </p>
          <p>
            It uses Windows’ capture-exclusion flag, on Windows 10 version 2004 or newer. The overlay marks itself green when it is hidden and
            amber when Windows refuses. A camera pointed at your screen still sees it.
          </p>
        </div>

        <div className="share__demo">
          <div className="share__switch" role="tablist" aria-label="Which view">
            {VIEWS.map((v) => (
              <button
                key={v.id}
                type="button"
                role="tab"
                aria-selected={view === v.id}
                aria-controls="share-view"
                className={`tab${view === v.id ? ' is-on' : ''}`}
                onClick={() => setView(v.id)}
              >
                {view === v.id ? <motion.span layoutId="share-pill" className="tab__pill" transition={{ type: 'spring', stiffness: 420, damping: 34 }} /> : null}
                <span className="tab__label">{v.label}</span>
              </button>
            ))}
          </div>

          <div
            id="share-view"
            role="tabpanel"
            className={`share__screen${shared ? ' is-shared' : ''}`}
            aria-label={shared ? 'The shared screen: the call goes out without the overlay' : 'Your monitor: the overlay floats over the call'}
          >
            <div className="share__call" aria-hidden="true">
              <img src={asset('icons/zoom.svg')} alt="" width="56" height="56" />
              <img src={asset('icons/google-meet.svg')} alt="" width="56" height="56" />
              <img src={asset('icons/teams.svg')} alt="" width="56" height="56" />
            </div>
            <AnimatePresence initial={false}>
              {!shared ? (
                <motion.div
                  key="overlay"
                  className="share__overlay"
                  initial={reduce ? { opacity: 0 } : { opacity: 0, y: 24, scale: 0.96 }}
                  animate={{ opacity: 1, y: 0, scale: 1 }}
                  exit={reduce ? { opacity: 0 } : { opacity: 0, scale: 0.92, filter: 'blur(8px)' }}
                  transition={{ duration: reduce ? 0.01 : 0.5, ease: [0.16, 1, 0.3, 1] }}
                >
                  <img src={asset('img/overlay.png')} alt="" width="875" height="795" loading="lazy" />
                  <span className="share__mark">hidden from screen share</span>
                </motion.div>
              ) : null}
            </AnimatePresence>
            {shared ? <span className="share__rec">Sharing</span> : null}
          </div>
        </div>
      </div>
    </section>
  );
}
