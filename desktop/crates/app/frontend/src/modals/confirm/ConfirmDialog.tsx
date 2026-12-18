import { useCallback, useRef, useState, type ReactNode } from 'react';
import AlertDialog from '../../ui/modal/AlertDialog';
import { t } from '../../i18n';

type Request = { message: string; action: string; resolve: (ok: boolean) => void };

export function useConfirm(): [ReactNode, (message: string, action: string) => Promise<boolean>] {
  const [request, setRequest] = useState<Request | null>(null);
  const requestRef = useRef<Request | null>(null);
  const confirm = useCallback((message: string, action: string) => new Promise<boolean>(resolve => {
    requestRef.current?.resolve(false);
    const next = { message, action, resolve };
    requestRef.current = next;
    setRequest(next);
  }), []);
  const answer = (ok: boolean) => { request?.resolve(ok); requestRef.current = null; setRequest(null); };
  const dialog = request && <AlertDialog label={t("Confirm")} message={request.message} onDismiss={() => answer(false)}>
    <button autoFocus onClick={() => answer(false)}>{t("Cancel")}</button>
    <button className="primary-action" onClick={() => answer(true)}>{request.action}</button>
  </AlertDialog>;
  return [dialog, confirm];
}
