import { useEffect, useRef } from 'react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import banner from '../banner.txt?raw';
import { REPO, VERSION } from '../content.js';
import { prefersReducedMotion } from '../ui/hooks.js';

const HELP = [
  `Open Parakeet ${VERSION} - floating AI interview copilot (Claude Code / Codex)`,
  REPO,
  '',
  'Usage:',
  '  open-parakeet                          start the app',
  '  open-parakeet --ask "question"         answer in the terminal (Claude Code)',
  '      [--engine codex] [--model <id>] [--image <file.png>]',
  '  open-parakeet --screenshot <file.png>  draw ~120 frames, save the window, exit',
  '  open-parakeet --version                print the version',
  '  open-parakeet --help                   show this help',
];

// The real `--help` output. When the terminal scrolls in, the command types itself
// and the output prints line by line; without scripting it is simply all there.
export default function Source() {
  const root = useRef(null);

  useEffect(() => {
    if (prefersReducedMotion()) return undefined;
    gsap.registerPlugin(ScrollTrigger);
    const ctx = gsap.context(() => {
      const cmd = root.current.querySelector('.term__cmd');
      const full = cmd.textContent;
      const state = { n: 0 };
      const tl = gsap.timeline({ scrollTrigger: { trigger: '.term', start: 'top 70%', once: true } });
      tl.set('.term__out > *', { opacity: 0 })
        .to(state, {
          n: full.length,
          duration: 0.9,
          ease: 'steps(20)',
          onUpdate: () => {
            cmd.textContent = full.slice(0, Math.round(state.n));
          },
        })
        .to('.term__out > *', { opacity: 1, duration: 0.01, stagger: 0.035 });
    }, root);
    return () => ctx.revert();
  }, []);

  return (
    <section className="section source" id="source" ref={root} aria-labelledby="source-h">
      <div className="container wrap split2 source__grid">
        <div className="source__text">
          <h2 id="source-h">Built in Rust and MIT-licensed</h2>
          <p className="lead">The whole source is on GitHub. Build it with cargo, or run open-parakeet --ask to get an answer in the terminal without the window.</p>
          <p>One .exe, no installer and no account with us. Settings live in ~/.openparakeet.</p>
          <a className="link" href={REPO}>
            Read the source on GitHub
          </a>
        </div>
        <div className="term" role="img" aria-label="A terminal running open-parakeet --help, showing the parakeet banner and the usage">
          <pre className="term__body" aria-hidden="true">
            <span className="term__prompt">&gt; </span>
            <span className="term__cmd">open-parakeet --help</span>
            {'\n'}
            <span className="term__out">
              <span className="term__banner">{banner.replace(/\s+$/, '')}</span>
              {'\n\n'}
              {HELP.map((l, i) => (
                <span key={i} className={i === 0 ? 'term__hl' : undefined}>
                  {l}
                  {'\n'}
                </span>
              ))}
            </span>
          </pre>
        </div>
      </div>
    </section>
  );
}
