import type { Topic } from '../helpTypes';
import { gettingStarted } from './gettingStarted.ts';
import { running } from './running.ts';
import { system } from './system.ts';
import { troubleshooting } from './troubleshooting.ts';

export const TOPICS: Topic[] = [...gettingStarted, ...running, ...troubleshooting, ...system];
export const SHORTCUTS_ID = 'shortcuts';
