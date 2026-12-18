export type GuestLink = { id: string; label: string; url: string | null; qr_svg: string | null; expires_ms: number; max_files: number; used: number; open: boolean };
export type FollowState = { state: 'off' | 'connecting' | 'following' | 'waiting'; message: string | null };
export type RoomSettingsView = {
  lan_enabled: boolean; congregation: boolean; urls: string[]; name_url: string | null; qr_svg: string | null;
  guests: GuestLink[]; following: { name: string; address: string; enabled: boolean } | null; follow_state: FollowState;
};
export type Found = { name: string; address: string };
export type Run = (command: string, args?: Record<string, unknown>) => Promise<void>;
