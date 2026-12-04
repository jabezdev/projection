import { useState } from 'react';
import { Icon } from '../../ui/Icons';
import type { useScreens } from './screens/useScreens';
import { ScreenSwitch } from './screens/ScreenSwitch';
import PreviewFrame from './PreviewFrame';

const KEY = 'palto.confidence.collapsed';
const read = () => { try { return localStorage.getItem(KEY) === '1'; } catch { return false; } };
const write = (value: boolean) => { try { localStorage.setItem(KEY, value ? '1' : '0'); } catch { return; } };

type Props = { aspect: number; loading?: boolean; screens: ReturnType<typeof useScreens> };

export default function ConfidencePanel({ aspect, loading, screens }: Props) {
  const [collapsed, setCollapsed] = useState(read);
  const toggle = () => setCollapsed(old => { write(!old); return !old; });
  return <section className={`output-panel confidence-panel ${collapsed ? 'is-collapsed' : ''}`} aria-label="Confidence">
    <header className="output-bar">
      <button className="confidence-toggle" aria-expanded={!collapsed} title={collapsed ? 'Show the confidence preview' : 'Hide the confidence preview'} onClick={toggle}>
        <Icon name="chevron"/><h2>Confidence</h2>
      </button>
      {loading && <span className="output-chip is-loading" role="status">Loading…</span>}
      <ScreenSwitch output="confidence" name="Confidence" screens={screens}/>
    </header>
    {!collapsed && <PreviewFrame target="confidence" label="Confidence output" aspect={aspect} className="confidence-preview-surface"/>}
  </section>;
}
