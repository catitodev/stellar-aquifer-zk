import {
  AreaChart,
  Area,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  Legend,
} from 'recharts';
import { Card } from '../ui/Card';
import { Spinner } from '../ui/Spinner';
import type { WaterReading } from '../../types';

interface WaterQualityChartProps {
  readings: WaterReading[];
  loading: boolean;
}

export function WaterQualityChart({ readings, loading }: WaterQualityChartProps) {
  if (loading) {
    return (
      <Card title="Water Quality">
        <Spinner size="lg" className="py-20" />
      </Card>
    );
  }

  const chartData = readings.slice(-30).map((r) => ({
    time: new Date(r.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }),
    turbidity: r.turbidity,
    ph: r.ph,
    temperature: r.temperature,
    dissolvedOxygen: r.dissolvedOxygen,
  }));

  return (
    <Card title="Water Quality" className="col-span-1 lg:col-span-2">
      <div className="h-64 sm:h-72 md:h-80">
        <ResponsiveContainer width="100%" height="100%">
          <AreaChart data={chartData} margin={{ top: 5, right: 10, left: 0, bottom: 5 }}>
            <defs>
              <linearGradient id="turbidityGrad" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#0ea5e9" stopOpacity={0.3} />
                <stop offset="95%" stopColor="#0ea5e9" stopOpacity={0} />
              </linearGradient>
              <linearGradient id="phGrad" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#10b981" stopOpacity={0.3} />
                <stop offset="95%" stopColor="#10b981" stopOpacity={0} />
              </linearGradient>
              <linearGradient id="tempGrad" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#f59e0b" stopOpacity={0.3} />
                <stop offset="95%" stopColor="#f59e0b" stopOpacity={0} />
              </linearGradient>
              <linearGradient id="doGrad" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#f43f5e" stopOpacity={0.3} />
                <stop offset="95%" stopColor="#f43f5e" stopOpacity={0} />
              </linearGradient>
            </defs>
            <CartesianGrid strokeDasharray="3 3" className="stroke-gray-200 dark:stroke-gray-700" />
            <XAxis dataKey="time" className="text-xs" tick={{ fontSize: 11 }} />
            <YAxis className="text-xs" tick={{ fontSize: 11 }} />
            <Tooltip
              contentStyle={{
                backgroundColor: 'var(--color-surface)',
                borderColor: 'var(--color-border)',
                borderRadius: '8px',
              }}
            />
            <Legend wrapperStyle={{ fontSize: '12px' }} />
            <Area
              type="monotone"
              dataKey="turbidity"
              name="Turbidity (NTU)"
              stroke="#0ea5e9"
              fill="url(#turbidityGrad)"
              strokeWidth={2}
            />
            <Area
              type="monotone"
              dataKey="ph"
              name="pH"
              stroke="#10b981"
              fill="url(#phGrad)"
              strokeWidth={2}
            />
            <Area
              type="monotone"
              dataKey="temperature"
              name="Temp (°C)"
              stroke="#f59e0b"
              fill="url(#tempGrad)"
              strokeWidth={2}
            />
            <Area
              type="monotone"
              dataKey="dissolvedOxygen"
              name="DO (mg/L)"
              stroke="#f43f5e"
              fill="url(#doGrad)"
              strokeWidth={2}
            />
          </AreaChart>
        </ResponsiveContainer>
      </div>
    </Card>
  );
}
