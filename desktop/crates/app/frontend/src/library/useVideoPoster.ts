import { isTauri } from '../api/tauri';
import { useMediaResource } from './useMediaUrl';

export function useVideoPoster(path: string) {
  return useMediaResource(isTauri() ? path : '', 'video_thumbnail').url;
}
