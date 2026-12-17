import { useEffect, useId, useRef, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import type { Output, Screens } from './useScreens';
import ScreenSettings from './ScreenSettings';

export function ScreenSwitch({ output, name, screens }: { output: Output; name: string; screens: Screens }) {
  const [open, setOpen] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const popoverId = useId();
  useEffect(() => {
    if (!open) return;
    const away = (event: PointerEvent) => { if (!root.current?.contains(event.target as Node)) setOpen(false); };
    const escape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      setOpen(false);
      root.current?.querySelector<HTMLButtonElement>('.screen-switch-more')?.focus();
    };
    document.addEventListener('pointerdown', away);
    document.addEventListener('keydown', escape);
    return () => { document.removeEventListener('pointerdown', away); document.removeEventListener('keydown', escape); };
  }, [open]);
  const { state } = screens;
  const current = state?.outputs[output];
  const monitor = current?.monitor == null ? null : state?.monitors[current.monitor] ?? null;
  const shown = Boolean(current?.shown);
  const suspended = Boolean(current?.suspended);
  const disconnected = Boolean(state && !monitor && !current?.geometry);
  const lower = name.toLowerCase();
  const statusLabel = suspended ? 'Paused' : disconnected ? 'No display' : shown ? (current?.singleMonitorFallback ? 'Window' : 'On') : 'Off';
  const title = suspended
    ? `The ${lower} display disconnected; it will return automatically when plugged back in`
    : disconnected
      ? `The ${lower} screen's display is disconnected`
      : current?.singleMonitorFallback && shown
        ? `Showing as a window on ${monitor?.name ?? 'this screen'} so it does not cover the controls`
        : monitor
          ? `${shown ? 'Showing' : 'Show'} on ${monitor.name}`
          : undefined;
  return <div className={`screen-switch${shown ? ' is-shown' : ''}${suspended ? ' is-suspended' : ''}`} ref={root}>
    <button className="screen-switch-show" role="switch" aria-checked={shown} aria-label={`Show the ${lower} screen`} disabled={!state || disconnected}
      title={title}
      onClick={() => screens.show(output, !shown)}>
      <Icon name={shown ? 'screen' : 'screen-off'}/><span>{statusLabel}</span>
    </button>
    <button className="screen-switch-more" aria-label={`${name} screen settings`} aria-haspopup="dialog" aria-expanded={open} aria-controls={open ? popoverId : undefined} disabled={!state}
      onClick={() => { if (!open) screens.reload(); setOpen(!open); }}>
      <Icon name="chevron"/>
    </button>
    {open && state && current && <div className="screen-popover" id={popoverId} role="dialog" aria-label={`${name} screen settings`} data-covers-monitors="">
      <ScreenSettings output={output} name={name} current={current} monitor={monitor} monitors={state.monitors} screens={screens}/>
    </div>}
  </div>;
}
