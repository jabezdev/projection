import type { CSSProperties } from 'react';
import { isShader, isVideoPath, shaderStyle, useOutputConfig, withOpacity } from '../output/preview';
import { useMediaResource } from '../library/useMediaUrl';
import { useVideoPoster } from '../library/useVideoPoster';
import { isTauri } from '../api/tauri';
import { mediaSource } from '../library/media';
import { withDefaultLook } from '../output/looks';
import type { OutputConfig } from '../output/outputState';

export function Background({ path, fit, small }: { path: string; fit?: 'cover' | 'contain' | 'blur_fill'; small?: boolean }) {
  const config = useOutputConfig();
  if (!path) return null;
  if (isShader(path)) return <span className="preview-bg is-shader" style={shaderStyle(path.slice(7), config)}/>;
  const resolved = fit ?? config.backgroundFit;
  return isVideoPath(path) ? <VideoStill path={path} fit={resolved === 'cover' ? 'cover' : 'contain'}/> : <ImageFill path={path} fit={resolved} small={small}/>;
}
function ImageFill({ path, fit, small }: { path: string; fit: 'cover' | 'contain' | 'blur_fill'; small?: boolean }) {
  const url = useMediaResource(path, small ? 'image_thumbnail' : 'resolve_media_path').url;
  if (!url) return null;
  if (fit === 'blur_fill') {
    return <>
      <img className="preview-bg" src={url} alt="" decoding="async" style={{ objectFit: 'cover', filter: 'blur(10px) brightness(0.75)', transform: 'scale(1.1)' }} draggable={false}/>
      <img className="preview-bg" src={url} alt="" decoding="async" style={{ objectFit: 'contain' }} draggable={false}/>
    </>;
  }
  return <img className="preview-bg" src={url} alt="" decoding="async" style={{ objectFit: fit }} draggable={false}/>;
}
function VideoStill({ path, fit }: { path: string; fit: 'cover' | 'contain' }) {
  const poster = useVideoPoster(path);
  if (!isTauri()) return <video className="preview-bg" src={mediaSource(path)} muted autoPlay loop playsInline style={{ objectFit: fit }}/>;
  return poster ? <img className="preview-bg" src={poster} alt="" decoding="async" style={{ objectFit: fit }} draggable={false}/> : null;
}

export function SlidePreview({ text, parallel, background, className = '', config }: { text: string; parallel?: string; background: string; className?: string; config?: OutputConfig }) {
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
  return <div className={`slide-preview ${className}`}>
    <Background path={background}/>
    {text && !parallel && <div className="slide-area" style={area}><div style={box}><p style={type}>{text}</p></div></div>}
    {text && parallel && <div className="slide-area" style={area}><div className="slide-parallel" style={box}>{[text, parallel].map((t, i) => <p key={i} style={{ ...type, fontSize: `${c.size * 0.55}cqw` }}>{t}</p>)}</div></div>}
  </div>;
}
