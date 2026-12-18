import { newId } from '../../api/models';
import { defaultOutputConfig, useOutputState, type Look, type OutputConfig } from '../../output/outputState';
import { changesFrom } from '../../output/looks';
import { t } from '../../i18n';

export function useLooks() {
  const [config, save] = useOutputState('config', defaultOutputConfig);
  return looksApi(config, save);
}

export function looksApi(config: OutputConfig, save: (config: OutputConfig) => Promise<void>) {
  const looks = config.looks ?? [];
  const put = (look: Look) => save({ ...config, looks: looks.some(l => l.id === look.id) ? looks.map(l => l.id === look.id ? look : l) : [...looks, look] });
  return {
    config, looks, defaultLook: config.defaultLook,
    saveLook: put,
    saveStyled: (id: string | null, name: string, styled: OutputConfig) => { const look = { id: id ?? newId(), name: name.trim() || t("My look"), changes: changesFrom(styled, config) }; return put(look).then(() => look); },
    deleteLook: (id: string) => save({ ...config, looks: looks.filter(l => l.id !== id), defaultLook: config.defaultLook === id ? looks.find(l => l.id !== id)?.id ?? '' : config.defaultLook }),
    makeDefault: (id: string) => save({ ...config, defaultLook: id }),
  };
}
export type Looks = ReturnType<typeof looksApi>;
