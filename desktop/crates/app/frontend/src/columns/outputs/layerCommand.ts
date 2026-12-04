import { invoke } from '../../api/tauri';
import type { LayerCommand } from '../../api/useEngine';

export const layerCommand = (command: LayerCommand) => invoke('engine_command', { command });
