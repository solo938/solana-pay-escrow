export { PricingEngine } from './pricing';
export type { DiscountResult, MerchantPricing } from './types';

export class SolanaPayEscrowSDK {
  static calculatePrice(originalPrice: number) {
    return PricingEngine.calculateMerchantPricing(originalPrice);
  }
  
  static getDiscount(originalPrice: number) {
    return PricingEngine.applyCreditCardDiscount(originalPrice);
  }
}
