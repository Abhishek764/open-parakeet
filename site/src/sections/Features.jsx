import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import SpotlightCard from '../ui/SpotlightCard.jsx';
import { asset } from '../content.js';

// At rest each card shows its fragment finished; hover or focus plays it again.
// Nothing loops on its own and nothing waits for the scroll.
function usePlay() {
  const [run, setRun] = useState(0);
  const replay = () => setRun((r) => r + 1);
  return [run, { onPointerEnter: replay, onFocus: replay }];
}

const ANSWER = 'A hash map stores key and value pairs and finds a key in O(1) on average.';

function StreamFragment({ run }) {
  const reduce = useReducedMotion();
  const [n, setN] = useState(ANSWER.length);
  useEffect(() => {
    if (!run || reduce) return undefined;
    setN(0);
    let i = 0;
    const id = setInterval(() => {
      i += 2;
      setN(Math.min(i, ANSWER.length));
      if (i >= ANSWER.length) clearInterval(id);
    }, 45);
    return () => clearInterval(id);
  }, [run, reduce]);
  return (
    <div className="frag frag--cli">
      <div className="frag__line">
        <img src={asset('icons/claude-code.svg')} alt="Claude Code" width="20" height="20" />
        <code>claude -p --output-format stream-json</code>
      </div>
      <div className="frag__line">
        <img className="on-dark" src={asset('icons/openai.svg')} alt="Codex" width="20" height="20" />
        <code>codex exec --json --ephemeral -</code>
      </div>
      <div className="frag__out" aria-label={ANSWER}>
        <span aria-hidden="true">{ANSWER.slice(0, n)}</span>
        <i className="caret" aria-hidden="true" />
      </div>
    </div>
  );
}

function CaptureFragment({ run }) {
  return (
    <div className="frag frag--cap">
      <div className="frag__shot" role="img" aria-label="A coding question on screen with a capture box drawn around it">
        <img src={asset('img/step-ask.png')} alt="" width="875" height="583" loading="lazy" />
        <span key={run} className="frag__box" aria-hidden="true" />
      </div>
      <div className="frag__caps">
        <span className="frag__thumb" style={{ backgroundImage: `url(${asset('img/step-ask.png')})` }} aria-hidden="true" />
        <span className="frag__thumb" style={{ backgroundImage: `url(${asset('img/setup.png')})` }} aria-hidden="true" />
        <span className="frag__thumb" style={{ backgroundImage: `url(${asset('img/step-engine.png')})` }} aria-hidden="true" />
        <span>3 of 7 captures attached</span>
      </div>
    </div>
  );
}

const CODE = {
  Py: `def get_prices(ids):
    cached = cache.get_many(ids)
    missing = [i for i in ids if i not in cached]
    return {**cached, **db.fetch_prices(missing)}`,
  'C++': `Prices get_prices(const vector<int>& ids) {
  Prices out = cache.get_many(ids);
  vector<int> missing;
  for (int id : ids) if (!out.count(id)) missing.push_back(id);
  out.merge(db.fetch_prices(missing));
  return out;
}`,
  Java: `Map<Integer, Price> getPrices(List<Integer> ids) {
  var out = cache.getMany(ids);
  var missing = ids.stream().filter(i -> !out.containsKey(i)).toList();
  out.putAll(db.fetchPrices(missing));
  return out;
}`,
  JS: `async function getPrices(ids) {
  const cached = await cache.getMany(ids);
  const missing = ids.filter((id) => !(id in cached));
  return { ...cached, ...(await db.fetchPrices(missing)) };
}`,
};

function CodeFragment() {
  const [lang, setLang] = useState('Py');
  const reduce = useReducedMotion();
  return (
    <div className="frag frag--code">
      <div className="tabs" role="tablist" aria-label="Code language">
        {Object.keys(CODE).map((l) => (
          <button
            key={l}
            type="button"
            role="tab"
            aria-selected={lang === l}
            className={`tab${lang === l ? ' is-on' : ''}`}
            onClick={() => setLang(l)}
          >
            {lang === l ? <motion.span layoutId="tab-pill" className="tab__pill" transition={{ type: 'spring', stiffness: 420, damping: 34 }} /> : null}
            <span className="tab__label">{l}</span>
          </button>
        ))}
      </div>
      <div className="code" role="tabpanel" aria-label={`${lang} version`}>
        <AnimatePresence mode="wait" initial={false}>
          <motion.pre
            key={lang}
            initial={reduce ? false : { opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            exit={reduce ? undefined : { opacity: 0, y: -6 }}
            transition={{ duration: 0.22 }}
          >
            {CODE[lang]}
          </motion.pre>
        </AnimatePresence>
      </div>
    </div>
  );
}

const SAID = 'So how would you make that lookup faster if the cache is cold?'.split(' ');

function ListenFragment({ run }) {
  return (
    <div className="frag frag--listen">
      <div className="frag__apps">
        <img src={asset('icons/zoom.svg')} alt="Zoom" width="28" height="28" />
        <img src={asset('icons/google-meet.svg')} alt="Google Meet" width="28" height="28" />
        <img src={asset('icons/teams.svg')} alt="Microsoft Teams" width="28" height="28" />
      </div>
      <div className="frag__said">
        <span className="frag__who">Interviewer</span>
        <p key={run} className="frag__words">
          {SAID.map((w, i) => (
            <span key={i} style={{ '--i': i }}>
              {w}{' '}
            </span>
          ))}
        </p>
      </div>
    </div>
  );
}

const CARDS = [
  { id: 'cli', title: 'Answers through your own CLI', body: 'Each question runs claude or codex on your PC, with no API key to paste.', Frag: StreamFragment, wide: true },
  { id: 'cap', title: 'Solves a problem on your screen', body: 'Drag a box around a coding question; up to 7 captures go with one ask.', Frag: CaptureFragment },
  { id: 'code', title: 'Rewrites code in four languages', body: 'Py, C++, Java and JS buttons redo the answer’s code; each version is kept.', Frag: CodeFragment },
  { id: 'listen', title: 'Hears the interviewer live', body: 'Call audio streams to Deepgram with your own key; sentences land in the transcript box.', Frag: ListenFragment, wide: true },
];

function Card({ card }) {
  const ref = useRef(null);
  const [run, handlers] = usePlay();
  const { Frag } = card;
  return (
    <SpotlightCard className={`card feature${card.wide ? ' feature--wide' : ''}`} {...handlers}>
      <div ref={ref} className="feature__visual panel frame ui" data-visual>
        <Frag run={run} />
      </div>
      <div className="feature__text">
        <h3>{card.title}</h3>
        <p>{card.body}</p>
      </div>
    </SpotlightCard>
  );
}

export default function Features() {
  return (
    <section className="section features" id="features" style={{ '--h': 2 }} aria-labelledby="features-h">
      <div className="container wrap">
        <h2 id="features-h">Four jobs during a live interview</h2>
        <div className="features__grid">
          {CARDS.map((c) => (
            <Card key={c.id} card={c} />
          ))}
        </div>
      </div>
    </section>
  );
}
