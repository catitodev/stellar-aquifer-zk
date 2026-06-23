import { useState, useEffect, useRef, useCallback } from 'react';
import type { AgentStatus } from '../types';

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? '';
const POLL_INTERVAL = 10_000;

interface HealthResponse {
  agents: AgentStatus[];
}

interface UseAgentHealthResult {
  agents: AgentStatus[];
  loading: boolean;
  error: string | null;
}

export function useAgentHealth(): UseAgentHealthResult {
  const [agents, setAgents] = useState<AgentStatus[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const intervalRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const fetchHealth = useCallback(async () => {
    try {
      const response = await fetch(`${API_BASE}/health`);
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }
      const data = (await response.json()) as HealthResponse;
      setAgents(data.agents);
      setError(null);
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to fetch health status';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void fetchHealth();

    intervalRef.current = setInterval(() => {
      void fetchHealth();
    }, POLL_INTERVAL);

    return () => {
      if (intervalRef.current) {
        clearInterval(intervalRef.current);
      }
    };
  }, [fetchHealth]);

  return { agents, loading, error };
}
