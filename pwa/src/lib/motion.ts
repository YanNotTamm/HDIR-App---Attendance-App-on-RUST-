import { useEffect, RefObject } from 'react';
import gsap from 'gsap';

/**
 * Staggered editorial reveal for `[data-reveal]` children inside containerRef.
 * Honors `prefers-reduced-motion` via gsap.matchMedia().
 */
export function useGsapReveal(containerRef: RefObject<HTMLElement | null>, deps: unknown[] = []) {
  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    const mm = gsap.matchMedia();
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      const targets = el.querySelectorAll('[data-reveal]');
      if (!targets.length) return;
      gsap.fromTo(
        targets,
        { y: 14, opacity: 0 },
        {
          y: 0,
          opacity: 1,
          duration: 0.42,
          stagger: 0.045,
          ease: 'power3.out',
          clearProps: 'transform,opacity',
        }
      );
    });

    return () => mm.revert();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
}

/** Tactile micro-feedback on button press for mobile responsiveness. */
export function pulseElement(el: HTMLElement | null) {
  if (!el || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  gsap.fromTo(
    el,
    { scale: 0.97 },
    { scale: 1, duration: 0.28, ease: 'back.out(2)', clearProps: 'transform' }
  );
}
