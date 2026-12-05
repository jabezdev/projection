import type { CSSProperties, ReactNode } from 'react';
import './kit.css';

export type Tally = 'air' | 'next' | 'sel' | 'off' | null | undefined | false;
export const tallyClass = (tally: Tally) => tally ? ` is-${tally}` : '';

type Flex = {
  children?: ReactNode; gap?: number; grow?: boolean | number; basis?: number | string; wrap?: boolean; center?: boolean; end?: boolean;
  scroll?: boolean; w?: number | string; h?: number | string; style?: CSSProperties; className?: string;
};

function flexStyle({ gap, grow, basis, w, h, style }: Flex): CSSProperties {
  return {
    ...(gap !== undefined && { gap }),
    ...(grow !== undefined && grow !== false && { flex: `${grow === true ? 1 : grow} 1 ${basis ?? 0}` }),
    ...(basis !== undefined && !grow && { flex: `0 0 ${typeof basis === 'number' ? `${basis}px` : basis}` }),
    ...(w !== undefined && { width: w, flexShrink: 0 }),
    ...(h !== undefined && { height: h, flexShrink: 0 }),
    ...style,
  };
}

function classes(base: string, props: Flex) {
  return [base, props.wrap && 'wf-wrap', props.center && 'wf-center', props.end && 'wf-end', props.scroll && 'wf-scroll', props.className].filter(Boolean).join(' ');
}

export const Row = (props: Flex) => <div className={classes('wf-row', props)} style={flexStyle(props)}>{props.children}</div>;
export const Col = (props: Flex) => <div className={classes('wf-col', props)} style={flexStyle(props)}>{props.children}</div>;
export const Spacer = () => <div className="wf-grow"/>;

export function Grid({ cols, gap, children, style }: { cols: number | string; gap?: number; children?: ReactNode; style?: CSSProperties }) {
  const template = typeof cols === 'number' ? `repeat(${cols}, minmax(0, 1fr))` : cols;
  return <div className="wf-grid" style={{ gridTemplateColumns: template, ...(gap !== undefined && { gap }), ...style }}>{children}</div>;
}

type BoxProps = Flex & { title?: ReactNode; actions?: ReactNode; flat?: boolean; dashed?: boolean; ghost?: boolean; tally?: Tally; onClick?: () => void };

export function Box(props: BoxProps) {
  const { title, actions, flat, dashed, ghost, tally, onClick, children } = props;
  const extra = [flat && 'is-flat', dashed && 'is-dashed', ghost && 'is-ghost'].filter(Boolean).join(' ');
  return <div className={`${classes('wf-box', props)} ${extra}${tallyClass(tally)}`} style={{ ...flexStyle(props), ...(onClick && { cursor: 'pointer' }) }} onClick={onClick}>
    {(title || actions) && <div className="wf-box-title"><span className="wf-grow">{title}</span>{actions}</div>}
    {children}
  </div>;
}

export function Screen({ children }: { children?: ReactNode }) {
  return <div className="wf">{children}</div>;
}
