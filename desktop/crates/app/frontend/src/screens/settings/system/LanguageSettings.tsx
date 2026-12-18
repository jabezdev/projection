import { LANGUAGES, language, setLanguage, t } from '../../../i18n';

export default function LanguageSettings() {
  return <fieldset><legend>{t("Language")}</legend>
    <label>{t("Interface language")}<select value={language()} onChange={e => setLanguage(e.target.value)}>
      {LANGUAGES.map(option => <option key={option.code} value={option.code}>{option.name}</option>)}
    </select></label>
    <small>{t("The control window reloads when you change this. The screens are not affected: they show lyrics in whatever language and direction they are written, including right-to-left scripts.")}</small>
  </fieldset>;
}
