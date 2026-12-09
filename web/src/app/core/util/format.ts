export function formatMoney(value: string | null | undefined): string {
  if (value == null || value === '') return '--';
  const parsed = Number(value);
  if (!Number.isFinite(parsed)) return '--';
  return new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(parsed);
}

export function formatCrypto(value: string | null | undefined, asset: string): string {
  if (value == null || value === '') return '--';
  const parsed = Number(value);
  if (!Number.isFinite(parsed)) return '--';
  return `${new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 8 }).format(parsed)} ${asset}`;
}

export function shortHash(hash: string | null | undefined, size = 10): string {
  if (!hash) return '--';
  return hash.length <= size * 2 ? hash : `${hash.slice(0, size)}...${hash.slice(-size)}`;
}

export function statusLabelPt(status: string | null | undefined): string {
  switch ((status ?? '').toLowerCase()) {
    case 'confirmed':
      return 'Confirmado';
    case 'pending':
      return 'Aguardando';
    case 'failed':
      return 'Nao confirmado';
    default:
      return status || '--';
  }
}
