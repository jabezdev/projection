import { useEffect, useRef, useState } from 'react';
import type { LiveService, ServiceItem } from '../../api/models';

type Pending = { id: string; reference: string; label: string };
type Args = { live: LiveService | null; activeItemId: string | null; activeStep: number | null; onCue: (itemId: string, index: number) => Promise<void> };

const plain = (caption: string) => caption.split(' (')[0];

export function useOnAir({ live, activeItemId, activeStep, onCue }: Args) {
  const [itemId, setItemId] = useState<string | null>(null);
  const pending = useRef<Pending | null>(null);
  const cue = useRef(onCue);
  useEffect(() => { cue.current = onCue; });
  const following = !!itemId && activeItemId === itemId;
  const saved = (live?.service.items.find(i => i.id === itemId) ?? null) as ServiceItem | null;
  const session = live?.items.find(i => i.id === itemId);
  const captions = session?.kind.kind === 'text' ? session.kind.data.captions ?? [] : [];
  const onAirLabel = following && activeStep !== null ? plain(captions[activeStep] ?? '') : '';

  useEffect(() => {
    const want = pending.current;
    if (!want || !live) return;
    const item = live.service.items.find(i => i.id === want.id);
    const shown = live.items.find(i => i.id === want.id);
    if (!item || item.content.kind !== 'scripture' || item.content.reference !== want.reference || shown?.kind.kind !== 'text') return;
    pending.current = null;
    const index = (shown.kind.data.captions ?? []).findIndex(c => plain(c) === want.label);
    void cue.current(want.id, Math.max(0, index));
  }, [live]);

  return {
    itemId, following, saved, onAirLabel,
    start: (id: string, reference: string, label: string) => { setItemId(id); pending.current = { id, reference, label }; },
    cueAfterSave: (reference: string, label: string) => { if (itemId) pending.current = { id: itemId, reference, label }; },
    cueNow: (label: string) => {
      if (!itemId) return;
      const index = captions.findIndex(c => plain(c) === label);
      if (index >= 0) void cue.current(itemId, index);
    },
  };
}
