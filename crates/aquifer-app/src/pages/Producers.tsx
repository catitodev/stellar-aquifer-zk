import { useState, useEffect, useCallback } from 'react';
import { Card } from '../components/ui/Card';
import { Badge } from '../components/ui/Badge';
import { Spinner } from '../components/ui/Spinner';
import type { ComplianceStatus, ComplianceLevel } from '../types';

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? '';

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

export function Producers() {
  const [producers, setProducers] = useState<ComplianceStatus[]>([]);
  const [loading, setLoading] = useState(true);
  const [filter, setFilter] = useState<ComplianceLevel | 'all'>('all');

  const fetchProducers = useCallback(async () => {
    try {
      const res = await fetch(`${API_BASE}/api/producers`);
      if (res.ok) {
        const data = (await res.json()) as ComplianceStatus[];
        setProducers(data);
      }
    } catch {
      // Network error handled silently
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void fetchProducers();
  }, [fetchProducers]);

  const filteredProducers =
    filter === 'all' ? producers : producers.filter((p) => p.level === filter);

  if (loading) {
    return (
      <div className="flex items-center justify-center py-20">
        <Spinner size="lg" />
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h2 className="text-2xl font-bold text-gray-900 dark:text-white">Producers</h2>
          <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
            Water producers and their compliance status
          </p>
        </div>
        <div className="flex gap-2">
          {(['all', 'compliant', 'non-compliant', 'pending'] as const).map((f) => (
            <button
              key={f}
              onClick={() => setFilter(f)}
              className={`px-3 py-1.5 text-xs font-medium rounded-lg transition-colors
                ${
                  filter === f
                    ? 'bg-primary-500 text-white'
                    : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
                }`}
            >
              {f === 'all' ? 'All' : f.charAt(0).toUpperCase() + f.slice(1)}
            </button>
          ))}
        </div>
      </div>

      {filteredProducers.length === 0 ? (
        <Card>
          <p className="text-gray-500 dark:text-gray-400 text-center py-8">
            No producers found{filter !== 'all' ? ` with status "${filter}"` : ''}.
          </p>
        </Card>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {filteredProducers.map((producer) => (
            <Card key={producer.producerId}>
              <div className="flex items-start justify-between mb-3">
                <div>
                  <h3 className="font-semibold text-gray-900 dark:text-white">
                    {producer.producerName}
                  </h3>
                  <p className="text-xs text-gray-500 dark:text-gray-400 font-mono mt-0.5">
                    {producer.producerId}
                  </p>
                </div>
                <Badge variant={getLevelVariant(producer.level)}>
                  {producer.level}
                </Badge>
              </div>

              <div className="space-y-2 text-sm">
                <div className="flex justify-between">
                  <span className="text-gray-500 dark:text-gray-400">Score</span>
                  <span className="font-medium text-gray-900 dark:text-white">{producer.score}%</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-500 dark:text-gray-400">Violations</span>
                  <span className="font-medium text-error-600 dark:text-error-400">
                    {producer.violations}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-500 dark:text-gray-400">Last Check</span>
                  <span className="text-gray-700 dark:text-gray-300">
                    {new Date(producer.lastCheck).toLocaleDateString()}
                  </span>
                </div>
              </div>

              {/* Score bar */}
              <div className="mt-3 pt-3 border-t border-gray-100 dark:border-gray-700">
                <div className="w-full h-2 bg-gray-100 dark:bg-gray-700 rounded-full overflow-hidden">
                  <div
                    className={`h-full rounded-full transition-all
                      ${producer.score >= 80 ? 'bg-success-500' : ''}
                      ${producer.score >= 50 && producer.score < 80 ? 'bg-warning-500' : ''}
                      ${producer.score < 50 ? 'bg-error-500' : ''}`}
                    style={{ width: `${producer.score}%` }}
                  />
                </div>
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
