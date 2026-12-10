import { FAQ, REPO } from '../content.js';

// Native disclosure widgets: they open without scripting and keep their state in the DOM.
export default function Questions() {
  return (
    <section className="section questions" id="questions" aria-labelledby="questions-h">
      <div className="container wrap split2 questions__grid">
        <div className="questions__text">
          <h2 id="questions-h">Questions</h2>
          <p>Something missing or broken? Open an issue on GitHub.</p>
          <a className="btn btn--ghost" href={`${REPO}/issues`}>
            Report a bug on GitHub
          </a>
        </div>
        <div className="faq">
          {FAQ.map((f, i) => (
            <details key={f.q} className="faq__item" open={i === 0}>
              <summary>
                <h3>{f.q}</h3>
                <span className="faq__icon" aria-hidden="true" />
              </summary>
              <p>{f.a}</p>
            </details>
          ))}
        </div>
      </div>
    </section>
  );
}
