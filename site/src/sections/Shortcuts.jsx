import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { SHORTCUTS } from '../content.js';

// A keyboard in perspective with the overlay's keys lit. Press one on your own keyboard,
// or click it, and the key goes down and its job shows beside the board.

const ROWS = [
  [['1'], ['2'], ['3'], ['4'], ['5'], ['6'], ['7'], ['8'], ['9', 'Digit9'], ['0', 'Digit0'], ['−', 'Minus'], ['=', 'Equal']],
  [['Q'], ['W', 'KeyW'], ['E'], ['R'], ['T'], ['Y'], ['U'], ['I', 'KeyI'], ['O'], ['P'], ['[', 'BracketLeft'], [']', 'BracketRight']],
  [['A', 'KeyA'], ['S', 'KeyS'], ['D', 'KeyD'], ['F'], ['G'], ['H', 'KeyH'], ['J', 'KeyJ'], ['K', 'KeyK'], ['L', 'KeyL'], [';'], ["'"]],
  [['Z'], ['X', 'KeyX'], ['C'], ['V'], ['B'], ['N'], ['M'], [','], ['.'], ['/']],
];

export default function Shortcuts() {
  const reduce = useReducedMotion();
  const byCode = useMemo(() => {
    const m = new Map();
    SHORTCUTS.forEach((s, i) => s.codes.forEach((c) => m.set(c, i)));
    return m;
  }, []);
  const [current, setCurrent] = useState(0);
  const [down, setDown] = useState(null);

  // Shift + Alt + key on the visitor's own keyboard presses the matching cap
  useEffect(() => {
    const onDown = (e) => {
      const t = e.target;
      if (t instanceof HTMLElement && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName))) return;
      if (e.ctrlKey || e.metaKey || !byCode.has(e.code)) return;
      setDown(e.code);
      setCurrent(byCode.get(e.code));
    };
    const onUp = () => setDown(null);
    window.addEventListener('keydown', onDown);
    window.addEventListener('keyup', onUp);
    return () => {
      window.removeEventListener('keydown', onDown);
      window.removeEventListener('keyup', onUp);
    };
  }, [byCode]);

  const s = SHORTCUTS[current] ?? SHORTCUTS[0];

  return (
    <section className="section shortcuts" id="shortcuts" aria-labelledby="shortcuts-h">
      <div className="container wrap split2 shortcuts__grid">
        <div className="shortcuts__text">
          <h2 id="shortcuts-h">Shortcuts that work while Zoom has focus</h2>
          <p className="lead">Each one is Shift + Alt + a key, registered with Windows, so the meeting window keeps the focus. Try the lit keys.</p>
          <div className="readout" aria-live="polite">
            <AnimatePresence mode="wait" initial={false}>
              <motion.div
                key={current}
                className="readout__in"
                initial={reduce ? false : { opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={reduce ? undefined : { opacity: 0, y: -10 }}
                transition={{ duration: 0.2 }}
              >
                <span className="readout__keys">
                  <kbd>Shift</kbd>
                  <kbd>Alt</kbd>
                  {(s.keys ?? []).map((k) => (
                    <kbd key={k} className="is-lit">
                      {k}
                    </kbd>
                  ))}
                </span>
                <span className="readout__name">{s.name}</span>
                <span className="readout__value">{s.value}</span>
              </motion.div>
            </AnimatePresence>
          </div>
          <details className="all-keys">
            <summary>All ten shortcuts</summary>
            <ul>
              {SHORTCUTS.map((sc) => (
                <li key={sc.name}>
                  <span className="all-keys__keys">
                    {sc.keys.map((k) => (
                      <kbd key={k}>{k}</kbd>
                    ))}
                  </span>
                  <span>{sc.name}</span>
                  <span className="all-keys__value">{sc.value}</span>
                </li>
              ))}
            </ul>
          </details>
        </div>

        <div className="board-wrap">
          <div className="board" role="group" aria-label="Overlay shortcuts">
            {ROWS.map((row, r) => (
              <div className="board__row" key={row[0][0]} style={{ '--indent': r }}>
                {row.map(([label, code]) => {
                  const idx = code ? byCode.get(code) : undefined;
                  const sc = idx === undefined ? undefined : SHORTCUTS[idx];
                  if (!sc) {
                    return (
                      <span key={label} className="cap" aria-hidden="true">
                        {label}
                      </span>
                    );
                  }
                  const on = idx === current;
                  return (
                    <button
                      key={label}
                      type="button"
                      className={`cap cap--lit${on ? ' is-current' : ''}${down === code ? ' is-down' : ''}`}
                      aria-label={`Shift Alt ${label}: ${sc.name}`}
                      aria-pressed={on}
                      onClick={() => setCurrent(idx)}
                      onPointerEnter={() => setCurrent(idx)}
                    >
                      {label}
                    </button>
                  );
                })}
              </div>
            ))}
            <div className="board__row board__row--mods">
              <span className="cap cap--mod cap--held" aria-hidden="true">
                Shift
              </span>
              <span className="cap cap--mod cap--held" aria-hidden="true">
                Alt
              </span>
              <span className="cap cap--space" aria-hidden="true" />
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
