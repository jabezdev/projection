import { useEffect, useId, useRef, useState } from 'react';
import { Icon } from '../../../ui/Icons';
import type { Output, Screens } from './useScreens';
import ScreenSettings from './ScreenSettings';
import { t } from '../../../i18n';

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
  const disconnected = Boolean(state && !monitor);
  const lower = name.toLowerCase();
  return <div className={`screen-switch${shown ? ' is-shown' : ''}`} ref={root}>
    <button className="screen-switch-show" role="switch" aria-checked={shown} aria-label={t("Show the {lower} screen", { lower })} disabled={!state || disconnected}
      title={disconnected ? t("The {lower} screen's display is disconnected", { lower }) : monitor ? (shown ? t("Showing on {name}", { name: monitor.name }) : t("Show on {name}", { name: monitor.name })) : undefined}
      onClick={() => screens.show(output, !shown)}>
      <Icon name={shown ? 'screen' : 'screen-off'}/><span>{disconnected ? t("No display") : shown ? t("On") : t("Off")}</span>
    </button>
    <button className="screen-switch-more" aria-label={t("{name} screen settings", { name })} aria-haspopup="dialog" aria-expanded={open} aria-controls={open ? popoverId : undefined} disabled={!state}
      onClick={() => { if (!open) screens.reload(); setOpen(!open); }}>
      <Icon name="chevron"/>
    </button>
    {open && state && current && <div className="screen-popover" id={popoverId} role="dialog" aria-label={t("{name} screen settings", { name })} data-covers-monitors="">
      <ScreenSettings output={output} name={name} current={current} monitor={monitor} monitors={state.monitors} screens={screens}/>
    </div>}
  </div>;
}
