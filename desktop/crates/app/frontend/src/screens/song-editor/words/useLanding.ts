import { useEffect, useRef } from 'react';
import { landingLine, type Landing } from '../../../song/landing';
import type { Found } from '../../../song/sheet';

export function useLanding(land: Landing | undefined, sheet: string, found: Found[], jump: (line: number) => void) {
  const latest = useRef({ jump, line: -1 });
  useEffect(() => { latest.current = { jump, line: land ? landingLine(sheet, found, land) : -1 }; });
  useEffect(() => {
    const frame = requestAnimationFrame(() => { const { jump: go, line } = latest.current; if (line >= 0) go(line); });
    return () => cancelAnimationFrame(frame);
  }, []);
}
