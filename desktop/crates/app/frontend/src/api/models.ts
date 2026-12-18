export type MediaFit = 'fit' | 'fill' | 'stretch';
export type VideoOptions = { confidence: boolean; looping: boolean; start_ms: number; end_ms: number | null; volume: number; rate_percent: number; fit?: MediaFit; advance_ms?: number };
export const defaultVideoOptions: VideoOptions = { confidence: false, looping: false, start_ms: 0, end_ms: null, volume: 100, rate_percent: 100 };
export type CaptureKind = 'screen' | 'window';
export type CaptureSource = { kind: CaptureKind; id: string; name: string };
export type CaptureFit = 'fit' | 'fill';
export type CaptureOptions = { projection: boolean; confidence: boolean; projection_fit: CaptureFit; confidence_fit: CaptureFit };
export const defaultCaptureOptions: CaptureOptions = { projection: true, confidence: false, projection_fit: 'fit', confidence_fit: 'fit' };
export type CaptureInput = { source: CaptureSource; options: CaptureOptions };
export type SlideSection = { name: string; start: number };

export type MediaKind = 'image' | 'video' | 'audio' | 'presentation';
export type MediaFile = { id: string; title: string; kind: MediaKind; hash?: string; path?: string; tags?: string[]; defaults?: VideoOptions };

export type SectionKind = 'verse' | 'pre_chorus' | 'chorus' | 'bridge' | 'intro' | 'outro' | 'tag' | 'other';
export type Section = { id: string; kind: SectionKind; number?: number; name?: string; color?: string; lyrics: string };
export type SectionPatch = Partial<Omit<Section, 'id'>>;
export type AuthorRole = 'words' | 'music' | 'translation';
export type Author = { name: string; role?: AuthorRole };
export type Credits = { authors?: Author[]; copyright?: string; ccli?: string; publisher?: string; year?: number };
export type CueUnit = 'line' | 'slide' | 'section';
export type CueEffect = { kind: string; ms: number };
export type CueEffects = { in?: CueEffect; hold?: CueEffect; out?: CueEffect };
export type EmphasisCue = { id: string; themeId: string; fields: Record<string, string>; autoOutMs?: number; sectionId?: string; slide: number; unit?: CueUnit; line?: number; occurrence?: number; auto?: boolean; effects?: CueEffects };
export type SongLook = { id?: string; changes?: Record<string, string> };
export type SongVersion = { id: string; number: number; sections: Section[]; arrangement: string[]; background?: string; cues?: EmphasisCue[]; look?: SongLook };
export type Song = { id: string; title: string; archived: boolean; credits: Credits; key?: string; tags: string[]; current: SongVersion };

export type Entry = { id: string; sectionId?: string; variation?: SectionPatch };
export type SongItem = { songId: string; versionId?: string; key?: string; arrangement?: Entry[]; cues?: EmphasisCue[] };
export type ItemContent =
  | ({ kind: 'song' } & SongItem)
  | { kind: 'text'; steps: string[] }
  | { kind: 'media'; mediaId: string; options: VideoOptions }
  | { kind: 'presentation'; mediaId?: string; slides: string[]; sections?: SlideSection[] }
  | { kind: 'capture'; options: CaptureOptions; source?: CaptureSource; inputs?: CaptureInput[] }
  | { kind: 'scripture'; reference: string; translation: string; parallel?: string; look?: string }
  | { kind: 'header' };
export type ServiceItem = { id: string; title?: string; notes?: string; background?: string; content: ItemContent };
export type Service = { id: string; scheduledAtMs: number; title: string; leader?: string; notes?: string; endedAtMs?: number; items: ServiceItem[] };

export type LiveCue = { cue: EmphasisCue; steps: number[] };
export type LiveSong = { song_id: string; version_id: string; sections: Section[]; title?: string; credits?: Credits; cues?: LiveCue[]; look?: SongLook };
export type TextSpanKind = 'red_letter' | 'verse_number';
export type TextSpan = { start: number; end: number; kind: TextSpanKind };
export type SessionItemKind =
  | { kind: 'text'; data: { steps: string[]; parallel?: string[]; captions?: string[]; spans?: TextSpan[][]; parallel_spans?: TextSpan[][] } }
  | { kind: 'image'; data: { path: string; options?: VideoOptions } }
  | { kind: 'video' | 'audio'; data: { path: string; options?: VideoOptions } }
  | { kind: 'presentation'; data: { path: string; slides?: string[]; sections?: SlideSection[] } }
  | { kind: 'capture'; data: { source: CaptureSource; options?: CaptureOptions; inputs?: CaptureInput[] } }
  | { kind: 'section'; data: Record<string, never> };
export type SessionItem = { id: string; title: string | null; kind: SessionItemKind; song?: LiveSong; background?: string };
export type LiveService = { service: Service; items: SessionItem[] };

const ALPHABET = '0123456789abcdefghjkmnpqrstvwxyz';
export function newId() {
  let time = Date.now();
  let out = '';
  for (let i = 0; i < 10; i++) { out = ALPHABET[time % 32] + out; time = Math.floor(time / 32); }
  const random = crypto.getRandomValues(new Uint8Array(13));
  for (const byte of random) out += ALPHABET[byte % 32];
  return out;
}

export const startOfToday = () => { const d = new Date(); d.setHours(0, 0, 0, 0); return d.getTime(); };
export const isPast = (service: Service, todayStartsAt = startOfToday()) => service.endedAtMs != null || service.scheduledAtMs < todayStartsAt;

export type Versification = 'english' | 'synodal' | 'vulgate' | 'hebrew';
export type BibleInfo = {
  id: string; name: string; abbreviation: string; language: string; bundled: boolean;
  versification?: Versification; license?: string; copyright?: string; publisher?: string; licensed?: boolean; online?: boolean;
};
export type OnlineSourceKind = 'hello_ao' | 'api_bible' | 'esv';
export type OnlineBible = {
  id: string; source: OnlineSourceKind; remoteId: string; name: string; abbreviation: string;
  language: string; licensed: boolean; copyright?: string;
};
export type OnlineBibleSettings = { hasEsvKey: boolean; hasApiBibleKey: boolean; enabled: OnlineBible[] };
export type BibleCatalogueItem = {
  id: string; name: string; abbreviation: string; language: string; languageName: string;
  license: string; copyright: string; url: string; versification: Versification; sizeKb: number; installed: boolean;
};
export type VersePlace = { book: number; chapter: number; verse: number };
export type PassageSlide = VersePlace & { text: string; parallel: string; caption: string; redLetter?: [number, number][]; parallelRedLetter?: [number, number][] };
export type Passage = { title: string; warning?: string | null; slides: PassageSlide[] };
export type BibleHit = VersePlace & { reference: string; text: string; translation?: string; abbreviation?: string };
export type BibleSearchScope = { kind: 'all' } | { kind: 'old_testament' } | { kind: 'new_testament' } | { kind: 'book'; book: number } | { kind: 'chapter'; book: number; chapter: number };
export type BibleSearchResults = { total: number; hits: BibleHit[] };
export type BibleLookup = { kind: 'reference'; interpreted: string; passage: Passage } | { kind: 'search'; results: BibleSearchResults };
export type VerseStep = 'prev_verse' | 'next_verse' | 'append_next' | 'shrink_end' | 'prev_chapter' | 'next_chapter';
export type SteppedPassage = { reference: string; places: VersePlace[]; focusIndex: number; focusLabel: string };
export type BibleBookmark = { id: string; reference: string; translation: string; parallel?: string; look?: string; label?: string; atMs: number };
export type BookOutline = { name: string; short: string; verses: number[] };

export type TemplatePart = { id: string; title: string; optional?: boolean; notes?: string; items: ServiceItem[] };
export type ServiceTemplate = { id: string; name: string; title?: string; weekday?: number; startMinutes?: number; parts: TemplatePart[] };

export type RecordKind = 'song' | 'service' | 'template' | 'media';
export type SyncState = 'off' | 'idle' | 'syncing' | 'offline' | 'error';
export type SyncStatus = { paired: boolean; deployment?: string; deviceName?: string; offline: boolean; state: SyncState; lastSyncedMs?: number; error?: string; pending: number; conflicts: number; uploads: number; downloads: number; liveService?: string };
export type Conflict = { id: string; kind: RecordKind; recordId: string; title: string; label: string; mine: unknown; theirs: unknown; keepMine: unknown; atMs: number };
