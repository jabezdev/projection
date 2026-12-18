import { Window } from 'happy-dom';

export function installDom() {
  const browser = new Window({ url: 'http://localhost/' });
  for (const name of ['window', 'document', 'HTMLElement', 'Node', 'MouseEvent', 'KeyboardEvent', 'Event', 'ResizeObserver']) {
    Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === 'window' ? browser : name === 'document' ? browser.document : browser[name] });
  }
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  return browser;
}

export function setValue(browser, element, value) {
  Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype, 'value').set.call(element, value);
  element.dispatchEvent(new browser.Event('input', { bubbles: true }));
}

export function buttonNamed(label) {
  return [...document.querySelectorAll('button')].find(node => node.getAttribute('aria-label') === label || node.textContent.trim() === label);
}
