export interface WalletConnector {
  connect(): Promise<string>;
  disconnect(): Promise<void>;
  getAddress(): Promise<string>;
  getNetwork(): Promise<'testnet' | 'mainnet'>;
  isAvailable(): boolean;
  signTransaction(xdr: string): Promise<string>;
}
