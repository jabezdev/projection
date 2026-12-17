import { sheetHtml, songSheet, type ChordStyle, type Section, type SheetSize } from "@magi/shared";
import { Printer } from "lucide-react";
import { useMemo, useState } from "react";

type Props = {
  title: string;
  songKey?: string;
  music?: { capo?: number; bpm?: number; meter?: string };
  sections: Section[];
  arrangement: string[];
  autoChorus?: boolean;
};

const KEYS = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

export function ChordSheet({ title, songKey, music, sections, arrangement, autoChorus }: Props) {
  const [style, setStyle] = useState<ChordStyle>("letters");
  const [playKey, setPlayKey] = useState("");
  const [size, setSize] = useState<SheetSize>("medium");
  const [error, setError] = useState("");
  const html = useMemo(
    () => sheetHtml([songSheet({ title, key: songKey, playKey: playKey || undefined, music, sections, arrangement, autoChorus, style })], size),
    [title, songKey, playKey, music, sections, arrangement, autoChorus, style, size],
  );
  const print = () => {
    setError("");
    const frame = document.createElement("iframe");
    frame.style.cssText = "position:fixed;width:0;height:0;border:0;visibility:hidden";
    frame.srcdoc = html;
    frame.onload = () => {
      try {
        frame.contentWindow?.print();
      } catch {
        setError("The print dialog did not open. Allow printing for this page and try again.");
      }
      setTimeout(() => frame.remove(), 60_000);
    };
    document.body.append(frame);
  };
  return (
    <section className="card space-y-3">
      <h2 className="eyebrow">Chord sheet</h2>
      <div className="flex flex-wrap items-end gap-3">
        <label className="space-y-1.5 text-xs font-medium text-muted">
          Chords as
          <select className="block bg-sunk text-sm" value={style} onChange={(e) => setStyle(e.target.value as ChordStyle)}>
            <option value="letters">Letters</option>
            <option value="shapes">Capo shapes</option>
            <option value="nashville">Nashville numbers</option>
          </select>
        </label>
        <label className="space-y-1.5 text-xs font-medium text-muted">
          Key
          <select className="block bg-sunk text-sm" value={playKey} onChange={(e) => setPlayKey(e.target.value)}>
            <option value="">{songKey ? `Song key (${songKey})` : "As written"}</option>
            {KEYS.map((k) => (
              <option key={k} value={k}>{k}</option>
            ))}
          </select>
        </label>
        <label className="space-y-1.5 text-xs font-medium text-muted">
          Text size
          <select className="block bg-sunk text-sm" value={size} onChange={(e) => setSize(e.target.value as SheetSize)}>
            <option value="small">Small</option>
            <option value="medium">Medium</option>
            <option value="large">Large</option>
          </select>
        </label>
        <button className="btn-primary inline-flex items-center gap-1.5" onClick={print}>
          <Printer size={14} />
          Print
        </button>
      </div>
      {error && <p className="text-sm text-variation">{error}</p>}
    </section>
  );
}
