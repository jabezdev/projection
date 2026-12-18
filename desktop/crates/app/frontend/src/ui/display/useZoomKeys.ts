import { useEffect } from 'react';
import { stepZoom, zoomDirection } from './displayPrefs';
import { getDisplayPrefs, setDisplayPrefs } from './displayStore';

export function useZoomKeys() {
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const direction = zoomDirection(event);
      if (direction === null) return;
      event.preventDefault();
      setDisplayPrefs({ zoom: stepZoom(getDisplayPrefs().zoom, direction) });
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
}
