import { useState, useCallback } from 'react';
import type { WalletState } from '../types';
import { FreighterConnector } from '../wallets/freighter';

const connector = new FreighterConnector();

export function useWallet() {
  const [state, setState] = useState<WalletState>({
    address: null,
    network: null,
    connected: false,
    connecting: false,
  });

  const connect = useCallback(async () => {
    setState((prev) => ({ ...prev, connecting: true }));
    try {
      const address = await connector.connect();
      const network = await connector.getNetwork();
      setState({
        address,
        network,
        connected: true,
        connecting: false,
      });
    } catch (error) {
      setState((prev) => ({ ...prev, connecting: false }));
      console.error('Wallet connection failed:', error);
      throw error;
    }
  }, []);

  const disconnect = useCallback(async () => {
    await connector.disconnect();
    setState({
      address: null,
      network: null,
      connected: false,
      connecting: false,
    });
  }, []);

  const signTransaction = useCallback(
    async (xdr: string): Promise<string> => {
      if (!state.connected) {
        throw new Error('Wallet not connected');
      }
      return connector.signTransaction(xdr);
    },
    [state.connected]
  );

  return {
    ...state,
    connect,
    disconnect,
    signTransaction,
  };
}
