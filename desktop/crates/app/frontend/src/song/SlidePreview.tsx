import type { CSSProperties } from 'react';
import { isShader, isVideoPath, shaderStyle, useOutputConfig, withOpacity } from '../output/preview';
import { useMediaResource } from '../library/useMediaUrl';
import { useVideoPoster } from '../library/useVideoPoster';
import { isTauri } from '../api/tauri';
import { mediaSource } from '../library/media';
import { withDefaultLook } from '../output/looks';
import type { OutputConfig } from '../output/outputState';

export function Background({ path, fit, small }: { path: string; fit?: 'cover' | 'contain'; small?: boolean }) {
  const config = useOutputConfig();
  if (!path) return null;
  if (isShader(path)) return <span className="preview-bg is-shader" style={shaderStyle(path.slice(7), config)}/>;
  return isVideoPath(path) ? <VideoStill path={path} fit={fit ?? config.backgroundFit}/> : <ImageFill path={path} fit={fit ?? config.backgroundFit} small={small}/>;
}
function ImageFill({ path, fit, small }: { path: string; fit: 'cover' | 'contain'; small?: boolean }) {
  const url = useMediaResource(path, small ? 'image_thumbnail' : 'resolve_media_path').url;
  return url ? <img className="preview-bg" src={url} alt="" decoding="async" style={{ objectFit: fit }} draggable={false}/> : null;
}
function VideoStill({ path, fit }: { path: string; fit: 'cover' | 'contain' }) {
  const poster = useVideoPoster(path);
  if (!isTauri()) return <video className="preview-bg" src={mediaSource(path)} muted autoPlay loop playsInline style={{ objectFit: fit }}/>;
  return poster ? <img className="preview-bg" src={poster} alt="" decoding="async" style={{ objectFit: fit }} draggable={false}/> : null;
}

function StyledBody({ text, verse, redLetter, config }: { text: string; verse?: number; redLetter?: [number, number][]; config: OutputConfig }) {
  const numColor = config.verseNumberColor || withOpacity(config.color, 75);
  const numNode = verse != null && config.verseNumbers !== 'hidden' ? (
    config.verseNumbers === 'superscript'
      ? <sup style={{ color: numColor, fontSize: '0.62em', verticalAlign: 'super', marginRight: '0.2em' }}>{verse}</sup>
      : <span style={{ color: numColor, marginRight: '0.25em' }}>{config.verseNumbers === 'bracketed' ? `[${verse}]` : verse}</span>
  ) : null;
  if (!config.redLetter || !redLetter?.length) {
    return <>{numNode}{text}</>;
  }
  const chars = Array.from(text);
  const parts: { text: string; red: boolean }[] = [];
  let cursor = 0;
  for (const [start, end] of redLetter) {
    const s = Math.max(cursor, Math.min(start, chars.length));
    const e = Math.max(s, Math.min(end, chars.length));
    if (s > cursor) parts.push({ text: chars.slice(cursor, s).join(''), red: false });
    if (e > s) parts.push({ text: chars.slice(s, e).join(''), red: true });
    cursor = e;
  }
  if (cursor < chars.length) parts.push({ text: chars.slice(cursor).join(''), red: false });
  return <>{numNode}{parts.map((p, i) => p.red ? <span key={i} style={{ color: config.redLetterColor }}>{p.text}</span> : <span key={i}>{p.text}</span>)}</>;
}

export function SlidePreview({ text, parallel, caption, verse, redLetter, parallelRedLetter, background, className = '', config }: {
  text: string; parallel?: string; caption?: string; verse?: number; redLetter?: [number, number][]; parallelRedLetter?: [number, number][]; background: string; className?: string; config?: OutputConfig;
}) {
  const shared = useOutputConfig();
  const c = config ?? withDefaultLook(shared);
  const px = (value: number) => `${value / 16}cqw`;
  const shadows = [
    c.textShadow && `${px(c.shadowOffsetX)} ${px(c.shadowOffsetY)} ${px(c.shadowSize)} ${withOpacity(c.shadowColor, c.shadowOpacity)}`,
    c.textGlow && c.glowSize > 0 && `0 0 ${px(c.glowSize)} ${withOpacity(c.glowColor, c.glowOpacity)}`,
  ].filter(Boolean).join(', ');
  const area: CSSProperties = { inset: `${c.marginY * 9 / 16}cqw ${c.marginX}cqw`, justifyContent: c.vertical === 'top' ? 'flex-start' : c.vertical === 'center' ? 'center' : 'flex-end' };
  const box: CSSProperties = { background: withOpacity(c.boxColor, c.boxOpacity), border: c.border > 0 ? `${px(c.border)} solid ${c.borderColor}` : undefined, padding: '0.4cqw 1cqw' };
  const type: CSSProperties = {
    fontFamily: `${JSON.stringify(c.font)}, sans-serif`, fontSize: `${c.size}cqw`, fontWeight: c.weight, fontStyle: c.italic ? 'italic' : 'normal',
    lineHeight: c.lineHeight, letterSpacing: px(c.letterSpacing), color: c.color, textAlign: c.align, textTransform: c.caps ? 'uppercase' : 'none',
    textShadow: shadows || 'none',
    WebkitTextStroke: c.textOutline && c.outlineWidth > 0 ? `${px(c.outlineWidth * 2)} ${c.outlineColor}` : undefined, paintOrder: 'stroke fill',
  };
  const shownCaption = caption && c.referencePosition !== 'hidden' ? (c.showTranslationName ? caption : caption.split(' (')[0]) : '';
  const captionStyle: CSSProperties = { ...type, fontSize: `${c.size * 0.42}cqw`, fontWeight: 600, fontStyle: 'normal', opacity: 0.8, margin: '0.25em 0' };
  return <div className={`slide-preview ${className}`}>
    <Background path={background}/>
    {text && !parallel && <div className="slide-area" style={area}><div style={box}>
      {shownCaption && c.referencePosition === 'top' && <p style={captionStyle}>{shownCaption}</p>}
      <p style={type}><StyledBody text={text} verse={verse} redLetter={redLetter} config={c}/></p>
      {shownCaption && c.referencePosition === 'bottom' && <p style={captionStyle}>{shownCaption}</p>}
    </div></div>}
    {text && parallel && <div className="slide-area" style={area}><div style={box}>
      {shownCaption && c.referencePosition === 'top' && <p style={captionStyle}>{shownCaption}</p>}
      <div className="slide-parallel">
        <p style={{ ...type, fontSize: `${c.size * 0.55}cqw` }}><StyledBody text={text} verse={verse} redLetter={redLetter} config={c}/></p>
        <p style={{ ...type, fontSize: `${c.size * 0.55}cqw` }}><StyledBody text={parallel} verse={verse} redLetter={parallelRedLetter} config={c}/></p>
      </div>
      {shownCaption && c.referencePosition === 'bottom' && <p style={captionStyle}>{shownCaption}</p>}
    </div></div>}
  </div>;
}
