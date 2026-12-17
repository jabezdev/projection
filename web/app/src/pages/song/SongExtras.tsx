import { formatLrcTime, type EndSlide, type EndSlideKind, type LyricTiming, type SongAudio, type TitleSlide } from "@magi/shared";
import { EditableText } from "../../components/EditableText";
import type { Save } from "./SongPage";

type Props = {
  notes?: string;
  languages?: string[];
  titleSlide?: TitleSlide;
  endSlide?: EndSlide;
  audio?: SongAudio;
  timings?: LyricTiming[];
  editable: boolean;
  onUpdateSong: (patch: { notes?: string; languages?: string[] }) => Promise<unknown>;
  save: Save;
};

export function SongExtras({ notes, languages, titleSlide, endSlide, audio, timings, editable, onUpdateSong, save }: Props) {
  const titleOn = !!titleSlide?.enabled;
  const endOn = !!endSlide?.enabled;
  const endKind: EndSlideKind = endSlide?.kind ?? "blank";

  return (
    <section className="card space-y-4">
      <h2 className="eyebrow">Notes, languages and slides</h2>
      <div className="grid gap-4 md:grid-cols-2">
        <div className="space-y-1.5">
          <label className="text-xs font-medium text-muted">Song notes (stage and operator only)</label>
          <EditableText
            multiline
            className="min-h-[3lh] bg-sunk text-sm"
            placeholder="Capo, intro cues, dynamics…"
            value={notes ?? ""}
            readOnly={!editable}
            onSave={(value) => onUpdateSong({ notes: value.trim() || undefined })}
          />
        </div>
        <div className="space-y-3">
          <div className="space-y-1.5">
            <label className="text-xs font-medium text-muted">Languages (comma-separated, e.g. en, es)</label>
            <EditableText
              className="bg-sunk text-sm"
              placeholder="en, es"
              value={(languages ?? []).join(", ")}
              readOnly={!editable}
              onSave={(value) => {
                const list = value.split(",").map((l) => l.trim()).filter(Boolean);
                return onUpdateSong({ languages: list.length ? list : [] });
              }}
            />
          </div>
          {audio?.mediaId && (
            <p className="text-xs text-muted">
              Attached audio linked ({audio.autoplay ? "autoplays on cue" : "manual play"}
              {audio.followLyrics ? ", timed lyrics enabled" : ""}).
            </p>
          )}
          {timings && timings.length > 0 && (
            <p className="text-xs text-faint">
              Timed lyrics: {timings.length} cues (first at {formatLrcTime(timings[0].atMs)}).
            </p>
          )}
        </div>
      </div>

      {editable && (
        <div className="grid gap-3 border-t border-line pt-3 sm:grid-cols-2">
          <div className="space-y-2">
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={titleOn}
                onChange={(e) =>
                  void save({
                    titleSlide: e.target.checked
                      ? { enabled: true, subtitle: titleSlide?.subtitle, showCredits: titleSlide?.showCredits ?? true }
                      : { enabled: false },
                  })
                }
              />
              Opening title slide
            </label>
            {titleOn && (
              <div className="space-y-2 pl-6">
                <EditableText
                  className="bg-sunk text-sm"
                  placeholder="Optional subtitle"
                  value={titleSlide?.subtitle ?? ""}
                  onSave={(subtitle) => save({ titleSlide: { enabled: true, subtitle: subtitle.trim() || undefined, showCredits: titleSlide?.showCredits } })}
                />
                <label className="flex items-center gap-2 text-xs text-muted">
                  <input
                    type="checkbox"
                    checked={!!titleSlide?.showCredits}
                    onChange={(e) => void save({ titleSlide: { enabled: true, subtitle: titleSlide?.subtitle, showCredits: e.target.checked } })}
                  />
                  Show authors and copyright caption
                </label>
              </div>
            )}
          </div>

          <div className="space-y-2">
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={endOn}
                onChange={(e) =>
                  void save({
                    endSlide: e.target.checked ? { enabled: true, kind: endKind, text: endSlide?.text } : { enabled: false, kind: endKind },
                  })
                }
              />
              Closing end slide
            </label>
            {endOn && (
              <div className="space-y-2 pl-6">
                <select
                  aria-label="End slide style"
                  className="w-full py-1 text-sm"
                  value={endKind}
                  onChange={(e) => void save({ endSlide: { enabled: true, kind: e.target.value as EndSlideKind, text: endSlide?.text } })}
                >
                  <option value="blank">Blank slide (background only)</option>
                  <option value="marker">End marker text</option>
                  <option value="title">Song title and credits</option>
                </select>
                {endKind === "marker" && (
                  <EditableText
                    className="bg-sunk text-sm"
                    placeholder="* * *"
                    value={endSlide?.text ?? ""}
                    onSave={(text) => save({ endSlide: { enabled: true, kind: "marker", text: text.trim() || undefined } })}
                  />
                )}
              </div>
            )}
          </div>
        </div>
      )}
    </section>
  );
}
