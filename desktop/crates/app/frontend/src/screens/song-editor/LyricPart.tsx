import { useLayoutEffect, useRef, type CSSProperties } from 'react';
import { Icon } from '../../ui/Icons';
import { sectionCode, sectionColor, sectionLabel, slideAtCaret, slides } from '../../song/song';
import type { Section } from '../../api/models';
import { t, tp } from '../../i18n';

export default function LyricPart({ part, active, onLyrics, onColor, onName, onCaret, onArrange, onDelete }: { part: Section; active: boolean; onLyrics: (lyrics: string) => void; onColor: (color: string) => void; onName: (name: string) => void; onCaret: (slide: number) => void; onArrange: () => void; onDelete: () => void }) {
  const input = useRef<HTMLTextAreaElement>(null);
  const count = slides(part).length;
  useLayoutEffect(() => {
    const textarea = input.current;
    if (!textarea) return;
    const resize = () => { textarea.style.height = '0px'; textarea.style.height = `${textarea.scrollHeight}px`; };
    resize();
    let width = 0;
    const observer = new ResizeObserver(entries => { const next = entries[0].contentRect.width; if (width !== next) { width = next; resize(); } });
    observer.observe(textarea.parentElement!);
    return () => observer.disconnect();
  }, [part.lyrics]);
  const caret = () => { const t = input.current; if (t) onCaret(slideAtCaret(t.value, t.selectionStart)); };
  const label = sectionLabel(part);
  return <article className={`lyric-part ${active ? 'is-active' : ''}`} style={{ '--part-color': sectionColor(part) } as CSSProperties}>
    <header>
      <strong className="part-code-badge">{sectionCode(part)}</strong>{part.kind === 'other' ? <input className="lyric-part-name" aria-label={t("Part name")} placeholder={t("Part name")} value={part.name ?? ''} onChange={e => onName(e.target.value)}/> : <span className="lyric-part-name">{label}</span>}<small>{tp(count, "{n} slide", "{n} slides")}</small>
      <span className="lyric-part-tools">
        <input type="color" aria-label={t("{label} colour", { label })} title={t("Part colour")} value={sectionColor(part)} onChange={e => onColor(e.target.value)}/>
        <button className="text-key" onClick={onArrange} title={t("Add another occurrence to the arrangement")}><Icon name="plus"/>{t("Arrangement")}</button>
        <button className="icon-button" aria-label={t("Delete {label}", { label })} onClick={onDelete}><Icon name="close"/></button>
      </span>
    </header>
    <textarea ref={input} id={`lyrics-${part.id}`} aria-label={t("{label} lyrics", { label })} rows={3} placeholder={t("Lines on the same slide\nstay together.\n\nA blank line starts the next slide.")} value={part.lyrics}
      onChange={e => { onLyrics(e.target.value); onCaret(slideAtCaret(e.target.value, e.target.selectionStart)); }} onSelect={caret} onFocus={caret} onClick={caret} onKeyUp={caret}/>
  </article>;
}
