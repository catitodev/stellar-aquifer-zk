import { useState, useEffect, useCallback } from 'react';
import { WaterQualityChart } from '../components/dashboard/WaterQualityChart';
import { ComplianceStatus } from '../components/dashboard/ComplianceStatus';
import { PaymentHistory } from '../components/dashboard/PaymentHistory';
import { AgentHealth } from '../components/dashboard/AgentHealth';
import { useReadings } from '../hooks/useReadings';
import { useAgentHealth } from '../hooks/useAgentHealth';
import type { ComplianceStatus as ComplianceStatusType, PaymentRecord } from '../types';

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? '';

export function Dashboard() {
  const { readings, loading: readingsLoading } = useReadings();
  const { agents, loading: agentsLoading, error: agentsError } = useAgentHealth();
  const [compliance, setCompliance] = useState<ComplianceStatusType | null>(null);
  const [payments, setPayments] = useState<PaymentRecord[]>([]);

  const fetchCompliance = useCallback(async () => {
    try {
      const res = await fetch(`${API_BASE}/api/compliance`);
      if (res.ok) {
        const data = (await res.json()) as ComplianceStatusType;
        setCompliance(data);
      }
    } catch {
      // Silently fail for demo
    }
  }, []);

  const fetchPayments = useCallback(async () => {
    try {
      const res = await fetch(`${API_BASE}/api/payments`);
      if (res.ok) {
        const data = (await res.json()) as PaymentRecord[];
        setPayments(data);
      }
    } catch {
      // Silently fail for demo
    }
  }, []);

  useEffect(() => {
    void fetchCompliance();
    void fetchPayments();
  }, [fetchCompliance, fetchPayments]);

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-2xl font-bold text-gray-900 dark:text-white">Dashboard</h2>
        <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
          Real-time water quality monitoring and compliance overview
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <WaterQualityChart readings={readings} loading={readingsLoading} />
        <ComplianceStatus data={compliance} />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <PaymentHistory payments={payments} limit={5} />
        <AgentHealth agents={agents} loading={agentsLoading} error={agentsError} />
      </div>
    </div>
  );
}
