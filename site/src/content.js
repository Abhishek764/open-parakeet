// Every fact on the page lives here, so the copy is checked in one place.
export const REPO = 'https://github.com/Abhishek764/open-parakeet';
export const VERSION = '0.1.0';
export const DOWNLOADS = {
  x64: `${REPO}/releases/latest/download/open-parakeet-windows-x64.zip`,
  arm64: `${REPO}/releases/latest/download/open-parakeet-windows-arm64.zip`,
};
export const BASE = import.meta.env.BASE_URL;
export const asset = (path) => `${BASE}${path}`;

export const NAV = [
  { href: '#features', label: 'Features' },
  { href: '#screen-share', label: 'Screen share' },
  { href: '#how', label: 'Setup' },
  { href: '#shortcuts', label: 'Shortcuts' },
  { href: '#questions', label: 'Questions' },
];

export const STEPS = [
  {
    title: 'Sign in to Claude Code or Codex once',
    body: 'Run claude, or codex login, in a terminal. Open Parakeet finds the CLI and uses that account.',
    img: 'img/step-engine.png',
    alt: 'The setup screen with Claude Code and Codex both found and a model picker',
    w: 800,
    h: 533,
  },
  {
    title: 'Add your resume and the job',
    body: 'A PDF, DOCX or TXT resume, the company and the job description. They stay in memory for the session.',
    img: 'img/step-details.png',
    alt: 'The interview details form with resume, company, job description and instructions',
    w: 800,
    h: 533,
  },
  {
    title: 'Press Shift + Alt + A to ask',
    body: 'The answer streams in with headings, bullets and code. The last 50 answers stay one key away.',
    img: 'img/step-ask.png',
    alt: 'The overlay with an interview question and its answer',
    w: 875,
    h: 583,
  },
];

// key: what the keycap shows; code: KeyboardEvent.code that lights it
export const SHORTCUTS = [
  { keys: ['A'], codes: ['KeyA'], name: 'Ask AI', value: 'typed box, else transcript' },
  { keys: ['S'], codes: ['KeyS'], name: 'Capture and analyze screen', value: 'up to 7' },
  { keys: ['D'], codes: ['KeyD'], name: 'Erase the input box', value: 'typed box first' },
  { keys: ['H'], codes: ['KeyH'], name: 'Collapse or expand', value: '48 px button' },
  { keys: ['[', ']'], codes: ['BracketLeft', 'BracketRight'], name: 'Previous or next answer', value: 'last 50' },
  { keys: ['W', 'X'], codes: ['KeyW', 'KeyX'], name: 'Scroll the answer', value: 'hold to repeat' },
  { keys: ['I', 'J', 'K', 'L'], codes: ['KeyI', 'KeyJ', 'KeyK', 'KeyL'], name: 'Move the overlay', value: '24 px a press' },
  { keys: ['−', '='], codes: ['Minus', 'Equal'], name: 'Less or more opaque', value: 'hold to ramp' },
  { keys: ['0'], codes: ['Digit0'], name: 'Hide at once', value: 'opacity 0' },
  { keys: ['9'], codes: ['Digit9'], name: 'Restore', value: 'opacity 0.9' },
];

export const FAQ = [
  {
    q: 'Is it free?',
    a: 'Yes, under the MIT License. You pay only for the Claude or ChatGPT plan behind your CLI, and for Deepgram if you turn on listening.',
  },
  {
    q: 'Where do my resume and answers go?',
    a: 'Only to the AI you picked, through its CLI. Resume and job text stay in memory; past answers are saved on your PC.',
  },
  {
    q: 'Which download do I need?',
    a: 'Most Windows PCs, with Intel or AMD chips, take x64. Laptops with a Snapdragon chip take ARM64. Settings, About shows which one you have.',
  },
  {
    q: 'Why does Windows warn me when I open it?',
    a: 'The .exe is not code-signed yet, so SmartScreen asks first. Choose More info, then Run anyway, or build it from source.',
  },
  {
    q: 'Can I use it in a real interview?',
    a: 'Check the rules of each interview or exam and follow them. It works as well for practice: ask it the questions you expect.',
  },
];
