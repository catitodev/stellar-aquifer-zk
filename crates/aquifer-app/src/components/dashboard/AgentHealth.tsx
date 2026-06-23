import { Card } from '../ui/Card';
import { Badge } from '../ui/Badge';
import { Spinner } from '../ui/Spinner';
import type { AgentStatus, AgentStatusLevel } from '../../types';

interface AgentHealthProps {
  agents: AgentStatus[];
  loading: boolean;
  error: string | null;
}

function getStatusVariant(status: AgentStatusLevel) {
  switch (status) {
    case 'healthy':
      return 'success' as const;
    case 'degraded':
      return 'warning' as const;
    case 'offline':
      return 'error' as const;
  }
}

const agentDescriptions: Record<string, string> = {
  vado: 'Validation & Data Orchestration',
  rivus: 'River Usage Settlements',
  karst: 'Knowledge & Reporting Service',
};

export function AgentHealth({ agents, loading, error }: AgentHealthProps) {
  if (loading) {
    return (
      <Card title="Agent Health">
        <Spinner size="md" className="py-8" />
      </Card>
    );
  }

  if (error) {
    return (
      <Card title="Agent Health">
        <p className="text-error-500 text-sm">{error}</p>
      </Card>
    );
  }

  if (agents.length === 0) {
    return (
      <Card title="Agent Health">
        <p className="text-gray-500 dark:text-gray-400 text-sm">No agents reporting.</p>
      </Card>
    );
  }

  return (
    <Card title="Agent Health">
      <div className="grid gap-3 sm:grid-cols-3">
        {agents.map((agent) => (
          <div
            key={agent.id}
            className="p-3 rounded-lg border border-gray-100 dark:border-gray-700 
              bg-gray-50 dark:bg-gray-900/50"
          >
            <div className="flex items-center justify-between mb-2">
              <span className="font-semibold text-sm text-gray-900 dark:text-white uppercase">
                {agent.name}
              </span>
              <Badge variant={getStatusVariant(agent.status)}>{agent.status}</Badge>
            </div>
            <p className="text-xs text-gray-500 dark:text-gray-400 mb-2">
              {agentDescriptions[agent.id] ?? ''}
            </p>
            <div className="space-y-1 text-xs text-gray-600 dark:text-gray-400">
              <div className="flex justify-between">
                <span>Uptime</span>
                <span className="font-mono">{agent.uptime}%</span>
              </div>
              <div className="flex justify-between">
                <span>Tasks</span>
                <span className="font-mono">{agent.tasksProcessed}</span>
              </div>
              <div className="flex justify-between">
                <span>Last Active</span>
                <span>{new Date(agent.lastActivity).toLocaleTimeString()}</span>
              </div>
            </div>
          </div>
        ))}
      </div>
    </Card>
  );
}
