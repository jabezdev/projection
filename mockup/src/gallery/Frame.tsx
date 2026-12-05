import { Component, useLayoutEffect, useRef, useState, type ReactNode } from 'react';

class Guard extends Component<{ children: ReactNode }, { error: string | null }> {
  state = { error: null as string | null };
  static getDerivedStateFromError(error: unknown) { return { error: String(error) }; }
  render() { return this.state.error ? <pre className="frame-error">{this.state.error}</pre> : this.props.children; }
}

export default function Frame({ size: [w, h], children }: { size: [number, number]; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(0);
  useLayoutEffect(() => {
    const el = ref.current!;
    const fit = () => setScale(Math.min(el.clientWidth / w, el.clientHeight / h));
    const observer = new ResizeObserver(fit);
    observer.observe(el);
    fit();
    return () => observer.disconnect();
  }, [w, h]);
  return <div ref={ref} className="frame">
    <div className="frame-stage" style={{ width: w * scale, height: h * scale }}>
      <div style={{ width: w, height: h, transform: `scale(${scale})`, transformOrigin: '0 0' }}><Guard>{children}</Guard></div>
    </div>
  </div>;
}
