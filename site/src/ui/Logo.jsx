// The Open Parakeet mark: a P whose bowl is the parakeet's head, eye cut out, beak in yellow.
export const LOGO_PATHS = {
  stem: 'M56,58 a20,20 0 0,1 40,0 V206 a20,20 0 0,1 -40,0Z',
  head: 'M70,106 a70,70 0 1,0 140,0 a70,70 0 1,0 -140,0Z M132,96 a18,18 0 1,0 36,0 a18,18 0 1,0 -36,0Z',
  beak: 'M204.90,79.78 Q236,92 234,146 Q218,128 206.57,127.63 Z',
};

export default function Logo({ size = 28, className = '' }) {
  return (
    <svg className={`logo ${className}`} width={size} height={size} viewBox="0 0 256 256" aria-hidden="true" focusable="false">
      <g transform="translate(-18,-4)">
        <path className="logo__body" d={LOGO_PATHS.stem} />
        <path className="logo__body" fillRule="evenodd" d={LOGO_PATHS.head} />
        <path className="logo__beak" d={LOGO_PATHS.beak} />
      </g>
    </svg>
  );
}
