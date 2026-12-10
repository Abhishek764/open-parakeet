import Logo from '../ui/Logo.jsx';
import Download from './Download.jsx';
import { REPO } from '../content.js';

export default function Footer() {
  return (
    <footer className="footer closing" aria-labelledby="download-h">
      <Download />
      <div className="container wrap footer__links">
        <div className="footer__grid">
          <div className="footer__brand">
            <a className="brand" href="#top">
              <Logo size={30} />
              <span>Open Parakeet</span>
            </a>
            <p>A free, open-source interview copilot for Windows.</p>
          </div>
          <nav className="footer__col" aria-labelledby="f-product">
            <h3 id="f-product">Product</h3>
            <ul>
              <li><a href="#features">Features</a></li>
              <li><a href="#how">Setup</a></li>
              <li><a href="#shortcuts">Shortcuts</a></li>
            </ul>
          </nav>
          <nav className="footer__col" aria-labelledby="f-project">
            <h3 id="f-project">Project</h3>
            <ul>
              <li><a href={REPO}>Source code</a></li>
              <li><a href={`${REPO}/releases`}>Releases</a></li>
              <li><a href={`${REPO}/blob/main/LICENSE`}>License</a></li>
            </ul>
          </nav>
          <nav className="footer__col" aria-labelledby="f-help">
            <h3 id="f-help">Help</h3>
            <ul>
              <li><a href="#questions">Questions</a></li>
              <li><a href={`${REPO}/issues`}>Report a bug</a></li>
            </ul>
          </nav>
        </div>
        <div className="footer__legal">
          <span>© 2026 Abhishek764, MIT License</span>
          <span>Product names and logos are trademarks of their owners. Brand icons from gilbarbara/logos, CC0. Background: Holo Mosaic from React Bits.</span>
        </div>
      </div>
    </footer>
  );
}
