import {
  isConnected,
  getPublicKey,
  signTransaction,
  getNetwork,
} from '@stellar/freighter-api';
import type { WalletConnector } from './interface';

export class FreighterConnector implements WalletConnector {
  async connect(): Promise<string> {
    const connected = await isConnected();
    if (!connected) {
      throw new Error('Freighter extension not found. Please install Freighter.');
    }
    const publicKey = await getPublicKey();
    if (!publicKey) {
      throw new Error('User denied access to Freighter.');
    }
    return publicKey;
  }

  async disconnect(): Promise<void> {
    // Freighter does not have a programmatic disconnect
    return;
  }

  async getAddress(): Promise<string> {
    const publicKey = await getPublicKey();
    if (!publicKey) {
      throw new Error('No address available. Connect wallet first.');
    }
    return publicKey;
  }

  async getNetwork(): Promise<'testnet' | 'mainnet'> {
    const network = await getNetwork();
    if (network === 'TESTNET' || network === 'testnet') {
      return 'testnet';
    }
    return 'mainnet';
  }

  isAvailable(): boolean {
    return typeof window !== 'undefined' && !!(window as Record<string, unknown>)['freighter'];
  }

  async signTransaction(xdr: string): Promise<string> {
    const network = await this.getNetwork();
    const networkPassphrase =
      network === 'testnet'
        ? 'Test SDF Network ; September 2015'
        : 'Public Global Stellar Network ; September 2015';

    const signed = await signTransaction(xdr, {
      networkPassphrase,
    });
    return signed;
  }
}
