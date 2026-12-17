import ResultDialog from './ResultDialog';
import { count, type ImportReport } from './api';

export default function ImportReportDialog({ report, onClose }: { report: ImportReport; onClose: () => void }) {
  const lead = report.imported.length ? `Added ${count(report.imported.length, 'song')} to the library.` : 'No songs were added.';
  return <ResultDialog title="Import finished" lead={lead} onClose={onClose} groups={[
    { heading: 'Added', items: report.imported },
    { heading: 'Skipped, already in the library', items: report.skipped.map(p => p.name) },
    { heading: 'Could not be read', items: report.failed.map(p => `${p.name}: ${p.detail}`) },
    { heading: 'Worth a look', items: report.notes.map(p => `${p.name}: ${p.detail}`) },
  ]}/>;
}
