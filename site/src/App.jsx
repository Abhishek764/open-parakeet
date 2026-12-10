import '@fontsource-variable/outfit';
import '@fontsource/jetbrains-mono/400.css';
import './styles/page.css';
import Nav from './sections/Nav.jsx';
import Hero from './sections/Hero.jsx';
import Steps from './sections/Steps.jsx';
import Features from './sections/Features.jsx';
import ShareHidden from './sections/ShareHidden.jsx';
import Shortcuts from './sections/Shortcuts.jsx';
import Source from './sections/Source.jsx';
import Questions from './sections/Questions.jsx';
import Footer from './sections/Footer.jsx';

export default function App() {
  return (
    <>
      <Nav />
      <main id="main">
        <Hero />
        <Features />
        <ShareHidden />
        <Steps />
        <Shortcuts />
        <Source />
        <Questions />
      </main>
      <Footer />
    </>
  );
}
