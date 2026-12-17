import { invoke } from '../api/tauri';
import type { Theme } from '../api/motion';

export type Problem = { name: string; detail: string };
export type ImportReport = { imported: string[]; skipped: Problem[]; failed: Problem[]; notes: Problem[] };
export type SongFormat = 'openlyrics' | 'chordpro' | 'text';
export type Cleaned = { title: string | null; key: string | null; authors: string[]; copyright: string | null; ccli: string | null; sheet: string; notes: string[] };
export type PackageExported = { path: string; songs: number; media: number; missing: string[] };
export type PackageImported = { serviceId: string; title: string; songsAdded: number; songsReused: number; mediaAdded: number; mediaReused: number; mediaMissing: string[] };
export type StagedRestore = { created: string; version: string; missing_media: number; source_dir: string | null };
export type DataFolder = { dir: string; default_dir: string; source: 'default' | 'chosen' | 'portable' | 'environment' };
export type DataMoved = { from: string; to: string; files: number; bytes: number };
export type ThemeImport = { imported: Theme[]; failed: string[]; fonts: string[] };

export const importSongs = () => invoke<ImportReport | null>('import_songs');
export const exportSongs = (ids: string[], format: SongFormat) => invoke<{ path: string; songs: number } | null>('export_songs', { ids, format });
export const cleanLyrics = (text: string) => invoke<Cleaned>('clean_lyrics', { text });
export const exportServicePackage = (serviceId: string, includeMedia: boolean) => invoke<PackageExported | null>('export_service_package', { serviceId, includeMedia });
export const importServicePackage = () => invoke<PackageImported | null>('import_service_package');
export const stageBackupRestore = () => invoke<StagedRestore | null>('stage_backup_restore');
export const cancelBackupRestore = () => invoke('cancel_backup_restore');
export const finishBackupRestore = () => invoke('finish_backup_restore');
export const restartApp = () => invoke('restart_app');
export const getDataFolder = () => invoke<DataFolder>('get_data_folder');
export const changeDataFolder = () => invoke<DataMoved | null>('change_data_folder');
export const openDataFolder = () => invoke('open_data_folder');
export const exportTheme = (themeId: string) => invoke<string | null>('export_theme', { themeId });
export const importThemes = () => invoke<ThemeImport | null>('import_themes');

export const count = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;
export const megabytes = (bytes: number) => bytes >= 2 ** 30 ? `${(bytes / 2 ** 30).toFixed(1)} GB` : `${Math.max(1, Math.round(bytes / 2 ** 20))} MB`;
