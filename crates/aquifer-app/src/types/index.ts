export interface WaterReading {
  id: string;
  producerId: string;
  timestamp: string;
  turbidity: number;
  ph: number;
  temperature: number;
  dissolvedOxygen: number;
  location: {
    lat: number;
    lng: number;
  };
  proofHash?: string;
  verified: boolean;
}

export type ComplianceLevel = 'compliant' | 'non-compliant' | 'pending';

export interface ComplianceStatus {
  producerId: string;
  producerName: string;
  level: ComplianceLevel;
  lastCheck: string;
  score: number;
  violations: number;
  history: Array<{
    date: string;
    level: ComplianceLevel;
  }>;
}

export type PaymentStatus = 'completed' | 'pending' | 'failed';

export interface PaymentRecord {
  id: string;
  producerId: string;
  producerName: string;
  amount: number;
  asset: string;
  status: PaymentStatus;
  txHash: string;
  timestamp: string;
  description: string;
}

export type AgentStatusLevel = 'healthy' | 'degraded' | 'offline';

export interface AgentStatus {
  name: string;
  id: 'vado' | 'rivus' | 'karst';
  status: AgentStatusLevel;
  lastActivity: string;
  uptime: number;
  tasksProcessed: number;
  errorRate: number;
}

export interface WalletState {
  address: string | null;
  network: 'testnet' | 'mainnet' | null;
  connected: boolean;
  connecting: boolean;
}
