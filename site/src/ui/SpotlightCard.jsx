import { useRef } from 'react';

// A card whose border and ground pick up a soft light under the pointer.
export default function SpotlightCard({ as: Tag = 'article', className = '', children, ...rest }) {
  const ref = useRef(null);
  const move = (e) => {
    const r = ref.current.getBoundingClientRect();
    ref.current.style.setProperty('--mx', `${e.clientX - r.left}px`);
    ref.current.style.setProperty('--my', `${e.clientY - r.top}px`);
  };
  return (
    <Tag ref={ref} className={`spot ${className}`} onPointerMove={move} {...rest}>
      {children}
    </Tag>
  );
}
