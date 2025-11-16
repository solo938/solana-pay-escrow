export interface DiscountResult {
  originalAmount: number;
  discountedAmount: number;
  discountAmount: number;
  discountPercentage: number;
  message: string;
}

export interface MerchantPricing {
  listPrice: number;
  solanaPayPrice: number;
  customerSavings: number;
  effectiveDiscountRate: number;
  explanation: string;
}
