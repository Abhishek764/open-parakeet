import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import { STEPS, asset } from '../content.js';

// The page's one scroll moment: the screen stays put on the right while the three steps
// pass on the left; each step that reaches the middle of the screen swaps the picture.
export default function Steps() {
  const root = useRef(null);
  const [active, setActive] = useState(0);
  const reduce = useReducedMotion();

  useEffect(() => {
    gsap.registerPlugin(ScrollTrigger);
    const ctx = gsap.context(() => {
      gsap.utils.toArray('.step').forEach((el, i) => {
        ScrollTrigger.create({
          trigger: el,
          start: 'top 55%',
          end: 'bottom 55%',
          onToggle: (self) => self.isActive && setActive(i),
        });
      });
      gsap.fromTo(
        '.steps__progress i',
        { scaleY: 0 },
        {
          scaleY: 1,
          ease: 'none',
          scrollTrigger: { trigger: '.steps__list', start: 'top 55%', end: 'bottom 55%', scrub: 0.4 },
        }
      );
    }, root);
    return () => ctx.revert();
  }, []);

  const step = STEPS[active] ?? STEPS[0];

  return (
    <section className="section steps" id="how" ref={root} data-moment="pinned-chapters" style={{ '--h': 2 }} aria-labelledby="how-h">
      <div className="container wrap split2 steps__grid">
        <div className="steps__text">
          <h2 id="how-h">Three steps from sign-in to answer</h2>
          <div className="steps__track">
            <div className="steps__progress" aria-hidden="true">
              <i />
            </div>
            <ol className="steps__list">
              {STEPS.map((s, i) => (
                <li key={s.title} className={`step${i === active ? ' is-active' : ''}`}>
                  <span className="step__num" aria-hidden="true">
                    {i + 1}
                  </span>
                  <h3>{s.title}</h3>
                  <p>{s.body}</p>
                  <img className="step__img" src={asset(s.img)} alt={s.alt} width={s.w} height={s.h} loading="lazy" />
                </li>
              ))}
            </ol>
          </div>
        </div>
        <div className="steps__stage" aria-hidden="true">
          <div className="steps__frame">
            <AnimatePresence initial={false} mode="popLayout">
              <motion.img
                key={step.img}
                src={asset(step.img)}
                alt=""
                width={step.w}
                height={step.h}
                initial={reduce ? { opacity: 0 } : { opacity: 0, clipPath: 'inset(0 0 100% 0)', scale: 1.04 }}
                animate={reduce ? { opacity: 1 } : { opacity: 1, clipPath: 'inset(0 0 0% 0)', scale: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: reduce ? 0.01 : 0.8, ease: [0.16, 1, 0.3, 1] }}
              />
            </AnimatePresence>
          </div>
        </div>
      </div>
    </section>
  );
}
