import { useState, useEffect, useCallback } from 'react';
import { Card } from '../components/ui/Card';
import { Badge } from '../components/ui/Badge';
import { Spinner } from '../components/ui/Spinner';
import type { PaymentRecord, PaymentStatus } from '../types';

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? '';

function getStatusVariant(status: PaymentStatus) {
  switch (status) {
    case 'completed':
      return 'success' as const;
    case 'pending':
      return 'warning' as const;
    case 'failed':
      return 'error' as const;
  }
}

function truncateHash(hash: string): string {
  if (hash.length <= 12) return hash;
  return `${hash.slice(0, 8)}...${hash.slice(-6)}`;
}

export function Payments() {
  const [payments, setPayments] = useState<PaymentRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [statusFilter, setStatusFilter] = useState<PaymentStatus | 'all'>('all');
  const [search, setSearch] = useState('');

  const fetchPayments = useCallback(async () => {
    try {
      const res = await fetch(`${API_BASE}/api/payments`);
      if (res.ok) {
        const data = (await res.json()) as PaymentRecord[];
        setPayments(data);
      }
    } catch {
      // Network error handled silently
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void fetchPayments();
  }, [fetchPayments]);

  const filteredPayments = payments.filter((p) => {
    if (statusFilter !== 'all' && p.status !== statusFilter) return false;
    if (search) {
      const term = search.toLowerCase();
      return (
        p.producerName.toLowerCase().includes(term) ||
        p.txHash.toLowerCase().includes(term) ||
        p.description.toLowerCase().includes(term)
      );
    }
    return true;
  });

  if (loading) {
    return (
      <div className="flex items-center justify-center py-20">
        <Spinner size="lg" />
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-gray-900 dark:text-white">Payments</h2>
        <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
          Complete payment history with transaction details
        </p>
      </div>

      {/* Filters */}
      <div className="flex flex-col sm:flex-row gap-3">
        <input
          type="text"
          placeholder="Search by producer, hash, or description..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          className="flex-1 px-4 py-2 text-sm rounded-lg border border-gray-300 dark:border-gray-600
            bg-white dark:bg-gray-800 text-gray-900 dark:text-white
            placeholder-gray-400 dark:placeholder-gray-500
            focus:outline-none focus:ring-2 focus:ring-primary-500 focus:border-transparent"
        />
        <div className="flex gap-2">
          {(['all', 'completed', 'pending', 'failed'] as const).map((s) => (
            <button
              key={s}
              onClick={() => setStatusFilter(s)}
              className={`px-3 py-2 text-xs font-medium rounded-lg transition-colors
                ${
                  statusFilter === s
                    ? 'bg-primary-500 text-white'
                    : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
                }`}
            >
              {s.charAt(0).toUpperCase() + s.slice(1)}
            </button>
          ))}
        </div>
      </div>

      {/* Payment table */}
      <Card>
        {filteredPayments.length === 0 ? (
          <p className="text-gray-500 dark:text-gray-400 text-center py-8">
            No payments found.
          </p>
        ) : (
          <div className="overflow-x-auto -mx-5 px-5">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-gray-100 dark:border-gray-700">
                  <th className="text-left py-3 text-xs font-medium text-gray-500 dark:text-gray-400">
                    Date
                  </th>
                  <th className="text-left py-3 text-xs font-medium text-gray-500 dark:text-gray-400">
                    Producer
                  </th>
                  <th className="text-left py-3 text-xs font-medium text-gray-500 dark:text-gray-400 hidden md:table-cell">
                    Description
                  </th>
                  <th className="text-right py-3 text-xs font-medium text-gray-500 dark:text-gray-400">
                    Amount
                  </th>
                  <th className="text-center py-3 text-xs font-medium text-gray-500 dark:text-gray-400">
                    Status
                  </th>
                  <th className="text-right py-3 text-xs font-medium text-gray-500 dark:text-gray-400 hidden sm:table-cell">
                    TX Hash
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-50 dark:divide-gray-700/50">
                {filteredPayments.map((payment) => (
                  <tr key={payment.id} className="hover:bg-gray-50 dark:hover:bg-gray-700/30">
                    <td className="py-3 text-gray-700 dark:text-gray-300 whitespace-nowrap">
                      {new Date(payment.timestamp).toLocaleDateString()}
                    </td>
                    <td className="py-3 text-gray-700 dark:text-gray-300">
                      {payment.producerName}
                    </td>
                    <td className="py-3 text-gray-500 dark:text-gray-400 hidden md:table-cell max-w-48 truncate">
                      {payment.description}
                    </td>
                    <td className="py-3 text-right font-mono text-gray-900 dark:text-white whitespace-nowrap">
                      {payment.amount} {payment.asset}
                    </td>
                    <td className="py-3 text-center">
                      <Badge variant={getStatusVariant(payment.status)}>
                        {payment.status}
                      </Badge>
                    </td>
                    <td className="py-3 text-right font-mono text-xs text-gray-500 dark:text-gray-400 hidden sm:table-cell">
                      {truncateHash(payment.txHash)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      {/* Summary */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <Card>
          <div className="text-center">
            <p className="text-2xl font-bold text-gray-900 dark:text-white">
              {payments.filter((p) => p.status === 'completed').length}
            </p>
            <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">Completed</p>
          </div>
        </Card>
        <Card>
          <div className="text-center">
            <p className="text-2xl font-bold text-warning-500">
              {payments.filter((p) => p.status === 'pending').length}
            </p>
            <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">Pending</p>
          </div>
        </Card>
        <Card>
          <div className="text-center">
            <p className="text-2xl font-bold text-error-500">
              {payments.filter((p) => p.status === 'failed').length}
            </p>
            <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">Failed</p>
          </div>
        </Card>
      </div>
    </div>
  );
}
