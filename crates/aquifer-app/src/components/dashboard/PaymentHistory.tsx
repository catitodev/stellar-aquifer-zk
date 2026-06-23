import { Card } from '../ui/Card';
import { Badge } from '../ui/Badge';
import type { PaymentRecord, PaymentStatus } from '../../types';

interface PaymentHistoryProps {
  payments: PaymentRecord[];
  limit?: number;
}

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
  return `${hash.slice(0, 6)}...${hash.slice(-4)}`;
}

export function PaymentHistory({ payments, limit }: PaymentHistoryProps) {
  const displayPayments = limit ? payments.slice(0, limit) : payments;

  return (
    <Card title="Payment History">
      {displayPayments.length === 0 ? (
        <p className="text-gray-500 dark:text-gray-400 text-sm">No payments recorded yet.</p>
      ) : (
        <div className="overflow-x-auto -mx-5 px-5">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-gray-100 dark:border-gray-700">
                <th className="text-left py-2 text-xs font-medium text-gray-500 dark:text-gray-400">
                  Date
                </th>
                <th className="text-left py-2 text-xs font-medium text-gray-500 dark:text-gray-400">
                  Producer
                </th>
                <th className="text-right py-2 text-xs font-medium text-gray-500 dark:text-gray-400">
                  Amount
                </th>
                <th className="text-center py-2 text-xs font-medium text-gray-500 dark:text-gray-400">
                  Status
                </th>
                <th className="text-right py-2 text-xs font-medium text-gray-500 dark:text-gray-400 hidden sm:table-cell">
                  TX Hash
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-50 dark:divide-gray-700/50">
              {displayPayments.map((payment) => (
                <tr key={payment.id} className="hover:bg-gray-50 dark:hover:bg-gray-700/30">
                  <td className="py-2.5 text-gray-700 dark:text-gray-300 whitespace-nowrap">
                    {new Date(payment.timestamp).toLocaleDateString()}
                  </td>
                  <td className="py-2.5 text-gray-700 dark:text-gray-300">
                    {payment.producerName}
                  </td>
                  <td className="py-2.5 text-right font-mono text-gray-900 dark:text-white">
                    {payment.amount} {payment.asset}
                  </td>
                  <td className="py-2.5 text-center">
                    <Badge variant={getStatusVariant(payment.status)}>
                      {payment.status}
                    </Badge>
                  </td>
                  <td className="py-2.5 text-right font-mono text-xs text-gray-500 dark:text-gray-400 hidden sm:table-cell">
                    {truncateHash(payment.txHash)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </Card>
  );
}
