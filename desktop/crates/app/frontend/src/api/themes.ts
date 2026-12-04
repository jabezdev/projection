import { invoke } from './tauri';
import { newId } from './models';
import type { MotionTemplate, Theme } from './motion';

export const listThemes = () => invoke<Theme[]>('list_themes');
export const saveTheme = (theme: Theme) => invoke('engine_command', { command: { type: 'save_theme', payload: { theme } } });
export const deleteTheme = (themeId: string) => invoke('engine_command', { command: { type: 'delete_theme', payload: { theme_id: themeId } } });
export const setItemTheme = (itemId: string, themeId: string | null) => invoke('engine_command', { command: { type: 'set_item_theme', payload: { item_id: itemId, theme_id: themeId } } });

export function blankMotion(): MotionTemplate {
  return { id: newId(), name: 'Blank', width: 1920, height: 1080, fps: 30, durationIn: 0.5, durationOut: 0.5, fields: [{ key: 'text', label: 'Text', default: 'Text' }], layers: [] };
}

export function newTheme(name: string, source?: Theme): Theme {
  const id = newId();
  const motion = source?.motion ? { ...structuredClone(source.motion), id: newId(), name } : { ...blankMotion(), name };
  return { id, name, motion };
}
