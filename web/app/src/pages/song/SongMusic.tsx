import type { edits } from "@magi/shared";
import { EditableText } from "../../components/EditableText";

type Music = NonNullable<edits.SongMusic>;
type Props = {
  songKey?: string;
  music?: Music;
  editable: boolean;
  onUpdateSong: (patch: { key?: string; music?: Music }) => Promise<unknown>;
};

const METERS = ["3/4", "2/4", "6/8", "12/8"];

export function SongMusic({ songKey, music, editable, onUpdateSong }: Props) {
  const set = (patch: Partial<Music>) => {
    const next = { ...music, ...patch };
    const clean: Music = {};
    if (next.capo) clean.capo = next.capo;
    if (next.bpm) clean.bpm = next.bpm;
    if (next.meter) clean.meter = next.meter;
    return onUpdateSong({ music: clean });
  };
  return (
    <section className="card space-y-3">
      <h2 className="eyebrow">Key and tempo</h2>
      <div className="grid gap-4 sm:grid-cols-4">
        <div className="space-y-1.5">
          <label className="text-xs font-medium text-muted">Key</label>
          <EditableText className="bg-sunk text-sm" placeholder="G" value={songKey ?? ""} readOnly={!editable} onSave={(value) => onUpdateSong({ key: value.trim() })} />
        </div>
        <div className="space-y-1.5">
          <label className="text-xs font-medium text-muted">Capo</label>
          <select
            className="w-full bg-sunk text-sm"
            disabled={!editable}
            value={music?.capo ?? 0}
            onChange={(e) => set({ capo: Number(e.target.value) || undefined })}
          >
            <option value={0}>No capo</option>
            {Array.from({ length: 11 }, (_, i) => i + 1).map((fret) => (
              <option key={fret} value={fret}>Fret {fret}</option>
            ))}
          </select>
        </div>
        <div className="space-y-1.5">
          <label className="text-xs font-medium text-muted">Tempo (BPM)</label>
          <EditableText
            className="bg-sunk text-sm"
            placeholder="72"
            value={music?.bpm ? String(music.bpm) : ""}
            readOnly={!editable}
            onSave={(value) => {
              const bpm = Math.round(Number(value));
              return set({ bpm: bpm >= 30 && bpm <= 300 ? bpm : undefined });
            }}
          />
        </div>
        <div className="space-y-1.5">
          <label className="text-xs font-medium text-muted">Time signature</label>
          <select className="w-full bg-sunk text-sm" disabled={!editable} value={music?.meter ?? ""} onChange={(e) => set({ meter: e.target.value || undefined })}>
            <option value="">4/4</option>
            {METERS.map((m) => (
              <option key={m} value={m}>{m}</option>
            ))}
          </select>
        </div>
      </div>
    </section>
  );
}
