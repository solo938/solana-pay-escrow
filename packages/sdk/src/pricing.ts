import { DiscountResult, MerchantPricing } from './types';

export class PricingEngine {
  private static readonly DEFAULT_DISCOUNT = 0.07; // 7%
  
  static applyCreditCardDiscount(originalAmount: number): DiscountResult {
    const discountAmount = originalAmount * this.DEFAULT_DISCOUNT;
    const discountedAmount = originalAmount - discountAmount;
    
    return {
      originalAmount,
      discountedAmount,
      discountAmount,
      discountPercentage: this.DEFAULT_DISCOUNT * 100,
      message: "7% discount from eliminated credit card fees"
    };
  }
  
  static calculateMerchantPricing(originalPrice: number): MerchantPricing {
    const discount = this.applyCreditCardDiscount(originalPrice);
    return {
      listPrice: originalPrice,
      solanaPayPrice: discount.discountedAmount,
      customerSavings: discount.discountAmount,
      effectiveDiscountRate: discount.discountPercentage,
      explanation: discount.message
    };
  }
}
