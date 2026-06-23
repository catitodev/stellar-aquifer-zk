import { Card } from '../ui/Card';
import { Badge } from '../ui/Badge';
import type { ComplianceStatus as ComplianceStatusType, ComplianceLevel } from '../../types';

interface ComplianceStatusProps {
  data: ComplianceStatusType | null;
}

function getLevelVariant(level: ComplianceLevel) {
  switch (level) {
    case 'compliant':
      return 'success' as const;
    case 'non-compliant':
      return 'error' as const;
    case 'pending':
      return 'warning' as const;
  }
}

function getLevelLabel(level: ComplianceLevel): string {
  switch (level) {
    case 'compliant':
      return 'Compliant';
    case 'non-compliant':
      return 'Non-Compliant';
    case 'pending':
      return 'Pending';
  }
}

export function ComplianceStatus({ data }: ComplianceStatusProps) {
  if (!data) {
    return (
      <Card title="Compliance Status">
        <p className="text-gray-500 dark:text-gray-400 text-sm">No compliance data available.</p>
      </Card>
    );
  }

  return (
    <Card title="Compliance Status">
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <span className="text-sm text-gray-600 dark:text-gray-400">Current Status</span>
          <Badge variant={getLevelVariant(data.level)}>{getLevelLabel(data.level)}</Badge>
        </div>

        <div className="flex items-center justify-between">
          <span className="text-sm text-gray-600 dark:text-gray-400">Score</span>
          <span className="text-lg font-semibold text-gray-900 dark:text-white">
            {data.score}%
          </span>
        </div>

        <div className="flex items-center justify-between">
          <span className="text-sm text-gray-600 dark:text-gray-400">Violations</span>
          <span className="text-sm font-medium text-error-600 dark:text-error-400">
            {data.violations}
          </span>
        </div>

        <div className="flex items-center justify-between">
          <span className="text-sm text-gray-600 dark:text-gray-400">Last Check</span>
          <span className="text-sm text-gray-700 dark:text-gray-300">
            {new Date(data.lastCheck).toLocaleDateString()}
          </span>
        </div>

        {data.history.length > 0 && (
          <div className="pt-3 border-t border-gray-100 dark:border-gray-700">
            <p className="text-xs font-medium text-gray-500 dark:text-gray-400 mb-2">History</p>
            <div className="flex gap-1.5 flex-wrap">
              {data.history.slice(-10).map((entry, idx) => (
                <div
                  key={idx}
                  className={`w-6 h-6 rounded-sm flex items-center justify-center text-xs
                    ${entry.level === 'compliant' ? 'bg-success-100 dark:bg-success-900/30' : ''}
                    ${entry.level === 'non-compliant' ? 'bg-error-100 dark:bg-error-900/30' : ''}
                    ${entry.level === 'pending' ? 'bg-warning-100 dark:bg-warning-900/30' : ''}`}
                  title={`${entry.date}: ${entry.level}`}
                >
                  {entry.level === 'compliant' ? '✓' : entry.level === 'non-compliant' ? '✗' : '?'}
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </Card>
  );
}
