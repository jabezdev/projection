import type { Catalog } from '../translate.ts';
import shell from './tl/shell.ts';
import rundown from './tl/rundown.ts';
import panes from './tl/panes.ts';
import modals from './tl/modals.ts';
import editors from './tl/editors.ts';
import library from './tl/library.ts';
import settings from './tl/settings.ts';
import motion from './tl/motion.ts';

const tl: Catalog = { ...shell, ...rundown, ...panes, ...modals, ...editors, ...library, ...settings, ...motion };

export default tl;
