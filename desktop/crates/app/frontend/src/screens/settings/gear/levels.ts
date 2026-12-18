import type { Level } from './gearTypes';

export function formatLevels(levels: Level[]): string {
  return levels.map(level => `${level.channel}=${level.value}`).join(' ');
}

export function parseLevels(text: string): Level[] | string {
  const levels = new Map<number, number>();
  for (const part of text.split(/[\s,;]+/).filter(Boolean)) {
    const match = /^(\d+)\s*=\s*(\d+)$/.exec(part);
    if (!match) return `"${part}" is not a level. Write a channel, an equals sign and a value, like 1=255.`;
    const channel = Number(match[1]);
    const value = Number(match[2]);
    if (channel < 1 || channel > 512) return `Channel ${channel} does not exist. Channels are numbered 1 to 512.`;
    if (value > 255) return `${value} is too high for channel ${channel}. Levels go from 0 to 255.`;
    levels.set(channel, value);
  }
  return [...levels].sort((a, b) => a[0] - b[0]).map(([channel, value]) => ({ channel, value }));
}
