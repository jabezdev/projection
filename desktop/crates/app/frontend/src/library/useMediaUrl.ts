import { useEffect, useState } from 'react';
import { invoke, isTauri } from '../api/tauri';
import { mediaSource } from './media';
import { t } from '../i18n';

type ImageCommand = 'resolve_media_path' | 'video_thumbnail' | 'image_thumbnail';
type ImageResource = { users: number; url: string; pending: Promise<string> };
const resources = new Map<string, ImageResource>();

async function loadImage(path: string, command: ImageCommand) {
  const file = await invoke<string>(command, { path }).catch(error => command === 'image_thumbnail' ? invoke<string>('resolve_media_path', { path }) : Promise.reject(error));
  const response = await fetch(mediaSource(file));
  if (!response.ok) throw new Error(t("Cannot load preview ({status})", { status: response.status }));
  return URL.createObjectURL(await response.blob());
}

function retainImage(path: string, command: ImageCommand) {
  const key = JSON.stringify([command, path]);
  let resource = resources.get(key);
  if (!resource) {
    const entry: ImageResource = {
      users: 0, url: '',
      pending: loadImage(path, command).then(url => {
        entry.url = url;
        if (resources.get(key) !== entry) URL.revokeObjectURL(url);
        return url;
      }).catch(error => {
        if (resources.get(key) === entry) resources.delete(key);
        throw error;
      }),
    };
    resource = entry;
    resources.set(key, entry);
  }
  const entry = resource;
  entry.users++;
  return {
    pending: entry.pending,
    release: () => {
      entry.users--;
      queueMicrotask(() => {
        if (entry.users || resources.get(key) !== entry) return;
        resources.delete(key);
        if (entry.url) URL.revokeObjectURL(entry.url);
      });
    },
  };
}

export function useMediaResource(path: string, command: ImageCommand = 'resolve_media_path') {
  const [resolved, setResolved] = useState({ path: '', command, url: '', error: '' });
  useEffect(() => {
    let disposed = false;
    let release: (() => void) | undefined;
    if (path && isTauri()) {
      const resource = retainImage(path, command);
      release = resource.release;
      void resource.pending.then(url => { if (!disposed) setResolved({ path, command, url, error: '' }); }).catch(error => { if (!disposed) setResolved({ path, command, url: '', error: String(error) }); });
    }
    return () => { disposed = true; release?.(); };
  }, [path, command]);
  return !path ? { url: '', error: '' } : !isTauri() ? { url: mediaSource(path), error: '' } : resolved.path === path && resolved.command === command ? resolved : { url: '', error: '' };
}

export function useMediaUrl(path: string) { return useMediaResource(path).url; }
