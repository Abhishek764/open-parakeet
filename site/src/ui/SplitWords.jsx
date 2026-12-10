import { Fragment } from 'react';

// Wraps each word in a clipped span so a heading can rise into place word by word.
// The spaces sit between the spans, where they cannot collapse.
export default function SplitWords({ text }) {
  return text.split(' ').map((word, i, all) => (
    <Fragment key={i}>
      <span className="split">
        <span className="split__in">{word}</span>
      </span>
      {i < all.length - 1 ? ' ' : null}
    </Fragment>
  ));
}
