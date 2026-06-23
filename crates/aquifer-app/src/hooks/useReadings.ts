import { useState, useEffect, useRef, useCallback } from 'react';
import type { WaterReading } from '../types';

const API_BASE = import.meta.env.VITE_API_BASE_URL ?? '';
const POLL_INTERVAL = 10_000;

interface UseReadingsResult {
  readings: WaterReading[];
  loading: boolean;
  error: string | null;
  refetch: () => void;
}

export function useReadings(): UseReadingsResult {
  const [readings, setReadings] = useState<WaterReading[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const intervalRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const fetchReadings = useCallback(async () => {
    try {
      const response = await fetch(`${API_BASE}/api/readings`);
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }
      const data = (await response.json()) as WaterReading[];
      setReadings(data);
      setError(null);
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Failed to fetch readings';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void fetchReadings();

    intervalRef.current = setInterval(() => {
      void fetchReadings();
    }, POLL_INTERVAL);

    return () => {
      if (intervalRef.current) {
        clearInterval(intervalRef.current);
      }
    };
  }, [fetchReadings]);

  return { readings, loading, error, refetch: fetchReadings };
}
