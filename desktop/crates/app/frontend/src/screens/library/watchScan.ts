export type WatchScan = { imported: number; folders: number; relinked: number; unreachable: string[] };

export function scanNotice(scan: WatchScan): string {
  const parts = [];
  if (scan.imported) parts.push(`Added ${scan.imported} new file${scan.imported === 1 ? '' : 's'} from watched folders.`);
  if (scan.relinked) parts.push(`Found ${scan.relinked} missing file${scan.relinked === 1 ? '' : 's'} again.`);
  if (scan.unreachable.length) parts.push(`Not reachable: ${scan.unreachable.join(', ')}.`);
  return parts.join(' ');
}
