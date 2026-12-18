export type Look = 'song' | 'scripture' | 'video' | 'slides' | 'camera' | 'logo' | 'black' | 'empty';
export const LOOKS: [Look, string][] = [
  ['song', 'Song'], ['scripture', 'Scripture'], ['video', 'Video'], ['slides', 'Slides and images'],
  ['camera', 'Camera or screen'], ['logo', 'Logo'], ['black', 'Black'], ['empty', 'Nothing on air'],
];

export type Health = { state: 'off' | 'connecting' | 'connected' | 'failed'; message: string };
export type Level = { channel: number; value: number };
export type Scene = { name: string; levels: Level[]; fade_ms: number };
export type Request = { method: string; path: string; body: string };
export type PresenterKind = 'pro_presenter' | 'open_lp' | 'custom';
export type Presenter = { name: string; enabled: boolean; kind: PresenterKind; host: string; port: number; next: Request; previous: Request; clear: Request };
export type Projector = { name: string; host: string; port: number; password: string };
export type LookActions = { obs_scene: string; atem_input: number; atem_key: boolean | null; dmx_scene: string; projector_blank: boolean | null };

export type GearConfig = {
  obs: { enabled: boolean; host: string; port: number; password: string };
  projectors: { enabled: boolean; list: Projector[] };
  atem: { enabled: boolean; host: string; keyer: number };
  dmx: { enabled: boolean; protocol: 'art_net' | 'sacn'; host: string; universe: number; scenes: Scene[] };
  presenters: { enabled: boolean; targets: Presenter[]; text_file: string };
  looks: Partial<Record<Look, LookActions>>;
};

export type ObsStatus = { health: Health; scenes: string[]; scene: string | null; streaming: boolean; recording: boolean; problem: string | null };
export type ProjectorStatus = { health: Health; name: string; power: 'unknown' | 'standby' | 'on' | 'cooling' | 'warming'; blanked: boolean | null; lamp_hours: number | null; fault: string | null; problem: string | null };
export type AtemStatus = { health: Health; product: string; sources: { id: number; name: string }[]; program: number | null; problem: string | null };
export type DmxStatus = { health: Health; scene: string | null; problem: string | null };
export type Named<T> = { name: string; host: string; status: T };
export type GearStatus = {
  obs: ObsStatus | null;
  projectors: Named<ProjectorStatus>[];
  atem: AtemStatus | null;
  dmx: DmxStatus | null;
  presenters: Named<{ health: Health }>[];
  text_file_problem: string | null;
};

export type GearAction =
  | { kind: 'obs_start_stream' | 'obs_stop_stream' | 'obs_start_recording' | 'obs_stop_recording' | 'atem_cut' | 'atem_auto' | 'lights_off' | 'probe_presenters' }
  | { kind: 'obs_scene' | 'lights_scene'; value: string }
  | { kind: 'projectors_power' | 'projectors_blank'; value: boolean }
  | { kind: 'atem_program'; value: number };

export const emptyRequest: Request = { method: 'GET', path: '', body: '' };
export const emptyActions: LookActions = { obs_scene: '', atem_input: 0, atem_key: null, dmx_scene: '', projector_blank: null };
