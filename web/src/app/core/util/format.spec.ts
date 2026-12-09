import { describe, expect, it } from 'vitest';
import { formatCrypto, formatMoney, shortHash, statusLabelPt } from './format';

describe('format helpers', () => {
  it('formats money values', () => {
    expect(formatMoney('12.5')).toContain('12,50');
    expect(formatMoney(null)).toBe('--');
  });

  it('formats crypto values with asset suffix', () => {
    expect(formatCrypto('1.5', 'USDC')).toContain('USDC');
    expect(formatCrypto('abc', 'XLM')).toBe('--');
  });

  it('shortens long hashes', () => {
    const hash = '1234567890abcdefghijklmnop';
    expect(shortHash(hash, 4)).toBe('1234...mnop');
    expect(shortHash('abc')).toBe('abc');
    expect(shortHash(null)).toBe('--');
  });

  it('maps status to pt-BR labels', () => {
    expect(statusLabelPt('confirmed')).toBe('Confirmado');
    expect(statusLabelPt('pending')).toBe('Aguardando');
    expect(statusLabelPt('failed')).toBe('Nao confirmado');
    expect(statusLabelPt(null)).toBe('--');
  });
});
