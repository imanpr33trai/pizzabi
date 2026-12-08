import type {
  CartItem,
  Coupon,
  DeliveryZone,
  FulfillmentType,
  OrderQuote,
  PizzaConfiguration,
  Product,
} from '../types/pizzora';

export const MAX_PIZZA_QTY = 25;
export const MAX_HALF_TOPPINGS = 10;
export const MAX_DISTINCT_HALF_TOPPINGS = 15;

/**
 * Exact integer-paise basis points calculation matching Kotlin PricingEngine.kt:
 * ROUND_HALF_UP -> (amount * bps + 5000) / 10000
 */
export function bpsOf(amountPaise: number, bps: number): number {
  if (amountPaise <= 0 || bps <= 0) return 0;
  const result = (BigInt(Math.round(amountPaise)) * BigInt(Math.round(bps)) + 5000n) / 10000n;
  return Number(result);
}

/**
 * Formats integer paise cleanly as INR currency string (e.g. "₹399.00").
 */
export function formatInr(paise: number): string {
  const safe = Math.round(paise);
  const sign = safe < 0 ? '-' : '';
  const abs = Math.abs(safe);
  const rupees = Math.floor(abs / 100);
  const rem = abs % 100;
  const formattedRupees = rupees.toLocaleString('en-IN');
  return `${sign}₹${formattedRupees}.${rem.toString().padStart(2, '0')}`;
}

/**
 * Half-and-Half averaged base price rounded HALF_UP plus surcharge.
 */
export function calcHalfAndHalfBasePaise(
  leftBasePaise: number,
  rightBasePaise: number,
  surchargePaise: number
): number {
  const sum = Math.round(leftBasePaise) + Math.round(rightBasePaise);
  const averaged = Math.floor((sum + 1) / 2);
  return averaged + Math.round(surchargePaise);
}

export interface UnitPriceDetails {
  unitPricePaise: number;
  basePaise: number;
  breakdown: Array<{ label: string; amountPaise: number }>;
  summaryText: string;
}

/**
 * Computes deterministic single-item price and human-readable line summary.
 * Zero-credit rule: removing default standard toppings yields 0 deduction.
 */
export function computeItemUnitPrice(
  product: Product,
  config: PizzaConfiguration,
  allProducts: Product[] = []
): UnitPriceDetails {
  const breakdown: Array<{ label: string; amountPaise: number }> = [];
  const summaryParts: string[] = [];

  const size = product.sizes.find((s) => s.id === config.sizeId) ?? product.sizes[0];
  let basePaise = size ? size.basePricePaise : product.basePricePaise;

  if (config.halfAndHalf && product.allowsHalfAndHalf) {
    const leftProduct = allProducts.find((p) => p.id === config.halfAndHalf?.leftProductId);
    const rightProduct = allProducts.find((p) => p.id === config.halfAndHalf?.rightProductId);
    const leftSize = leftProduct?.sizes.find((s) => s.code === size?.code) ?? leftProduct?.sizes[0];
    const rightSize = rightProduct?.sizes.find((s) => s.code === size?.code) ?? rightProduct?.sizes[0];
    const leftBase = leftSize?.basePricePaise ?? config.halfAndHalf.leftBasePricePaise;
    const rightBase = rightSize?.basePricePaise ?? config.halfAndHalf.rightBasePricePaise;

    basePaise = calcHalfAndHalfBasePaise(
      leftBase,
      rightBase,
      product.halfAndHalfSurchargePaise
    );
    breakdown.push({
      label: `Half & Half (${size?.label ?? 'Medium'}): ${config.halfAndHalf.leftProductName} / ${config.halfAndHalf.rightProductName}`,
      amountPaise: basePaise,
    });
    summaryParts.push(
      `${size?.label ?? 'Regular'} · ½ ${config.halfAndHalf.leftProductName} + ½ ${config.halfAndHalf.rightProductName}`
    );
  } else {
    breakdown.push({
      label: size ? `${product.name} (${size.label})` : product.name,
      amountPaise: basePaise,
    });
    if (size) summaryParts.push(size.label);
  }

  let modifiersTotal = 0;

  // Crust
  const crust = product.crusts.find((c) => c.id === config.crustId);
  if (crust) {
    summaryParts.push(crust.name);
    if (crust.extraPricePaise > 0) {
      modifiersTotal += crust.extraPricePaise;
      breakdown.push({ label: `Crust: ${crust.name}`, amountPaise: crust.extraPricePaise });
    }
  }

  // Cheese (Phase 8)
  const cheese = product.cheeses.find((c) => c.id === config.cheeseId);
  if (cheese) {
    if (!cheese.isDefault || cheese.extraPricePaise > 0) {
      summaryParts.push(cheese.name);
    }
    if (cheese.extraPricePaise > 0) {
      modifiersTotal += cheese.extraPricePaise;
      breakdown.push({ label: `Cheese: ${cheese.name}`, amountPaise: cheese.extraPricePaise });
    }
  }

  // Sauce (Phase 8)
  const sauce = product.sauces.find((s) => s.id === config.sauceId);
  if (sauce) {
    if (!sauce.isDefault || sauce.extraPricePaise > 0) {
      summaryParts.push(sauce.name);
    }
    if (sauce.extraPricePaise > 0) {
      modifiersTotal += sauce.extraPricePaise;
      breakdown.push({ label: `Sauce: ${sauce.name}`, amountPaise: sauce.extraPricePaise });
    }
  }

  // Removed standard toppings -> zero credit
  if (config.removedStandardToppingIds.length > 0) {
    const removedNames = config.removedStandardToppingIds
      .map((id) => product.standardToppings.find((t) => t.id === id)?.name)
      .filter((n): n is string => Boolean(n));
    if (removedNames.length > 0) {
      summaryParts.push(`No ${removedNames.join(', ')}`);
      breakdown.push({
        label: `Removed: ${removedNames.join(', ')} (standard)`,
        amountPaise: 0,
      });
    }
  }

  // Added non-default standard toppings
  for (const id of config.addedStandardToppingIds) {
    const top = product.standardToppings.find((t) => t.id === id);
    if (top && !top.isStandardDefault) {
      modifiersTotal += top.extraPricePaise;
      summaryParts.push(`+ ${top.name}`);
      breakdown.push({ label: `+ ${top.name}`, amountPaise: top.extraPricePaise });
    }
  }

  // Extra toppings
  for (const id of config.extraToppingIds) {
    const top = product.extraToppings.find((t) => t.id === id);
    if (top) {
      modifiersTotal += top.extraPricePaise;
      summaryParts.push(`+ ${top.name}`);
      breakdown.push({ label: `+ ${top.name}`, amountPaise: top.extraPricePaise });
    }
  }

  // Half & Half extra side toppings
  if (config.halfAndHalf) {
    for (const id of config.halfAndHalf.leftToppingIds) {
      const top = product.extraToppings.find((t) => t.id === id);
      if (top) {
        modifiersTotal += top.extraPricePaise;
        summaryParts.push(`L: ${top.name}`);
        breakdown.push({ label: `Left ½: ${top.name}`, amountPaise: top.extraPricePaise });
      }
    }
    for (const id of config.halfAndHalf.rightToppingIds) {
      const top = product.extraToppings.find((t) => t.id === id);
      if (top) {
        modifiersTotal += top.extraPricePaise;
        summaryParts.push(`R: ${top.name}`);
        breakdown.push({ label: `Right ½: ${top.name}`, amountPaise: top.extraPricePaise });
      }
    }
  }

  if (config.specialInstructions.trim()) {
    summaryParts.push(`Note: "${config.specialInstructions.trim()}"`);
  }

  return {
    unitPricePaise: basePaise + modifiersTotal,
    basePaise,
    breakdown,
    summaryText: summaryParts.join(' · ') || 'Standard build',
  };
}

/**
 * Authoritative 13-step checkout quote calculation matching PricingEngine.kt.
 * Tax is strictly calculated on discounted taxable items — NEVER on deliveryFeePaise.
 */
export function computeOrderQuote(params: {
  cart: CartItem[];
  products: Product[];
  coupons: Coupon[];
  zones: DeliveryZone[];
  couponCode: string | null;
  fulfillmentType: FulfillmentType;
  pincode: string;
  taxBps: number;
  isAcceptingOrders: boolean;
}): OrderQuote {
  const {
    cart,
    products,
    coupons,
    zones,
    couponCode,
    fulfillmentType,
    pincode,
    taxBps,
    isAcceptingOrders,
  } = params;

  let subtotalPaise = 0;
  for (const item of cart) {
    const product = products.find((p) => p.id === item.productId);
    if (!product) continue;
    const unit = computeItemUnitPrice(product, item.config, products);
    subtotalPaise += unit.unitPricePaise * item.quantity;
  }

  // Coupon evaluation on pre-discount subtotalPaise
  let appliedCoupon: Coupon | null = null;
  let couponError: string | null = null;
  let discountPaise = 0;

  if (couponCode && couponCode.trim().length > 0) {
    const normalized = couponCode.trim().toUpperCase();
    const candidate = coupons.find((c) => c.code.toUpperCase() === normalized);
    if (!candidate) {
      couponError = `Coupon "${normalized}" was not found.`;
    } else if (!candidate.isActive) {
      couponError = `Coupon "${normalized}" is currently paused.`;
    } else if (subtotalPaise < candidate.minOrderPaise) {
      couponError = `Requires minimum order of ${formatInr(candidate.minOrderPaise)} before discounts.`;
    } else {
      appliedCoupon = candidate;
      if (candidate.discountType === 'PERCENT_BPS') {
        discountPaise = bpsOf(subtotalPaise, candidate.discountValue);
        if (candidate.maxDiscountPaise !== null && candidate.maxDiscountPaise > 0) {
          discountPaise = Math.min(discountPaise, candidate.maxDiscountPaise);
        }
      } else {
        discountPaise = candidate.discountValue;
      }
      discountPaise = Math.min(discountPaise, subtotalPaise);
    }
  }

  const taxableSubtotalPaise = Math.max(0, subtotalPaise - discountPaise);
  const taxPaise = bpsOf(taxableSubtotalPaise, taxBps);
  const cgstPaise = Math.floor(taxPaise / 2);
  const sgstPaise = taxPaise - cgstPaise;

  // Delivery zone & serviceability
  let matchedZone: DeliveryZone | null = null;
  let deliveryFeePaise = 0;
  let serviceabilityError: string | null = null;

  if (fulfillmentType === 'DELIVERY') {
    const cleanPin = pincode.trim();
    if (!cleanPin) {
      serviceabilityError = 'Select a delivery address or enter a 6-digit pincode.';
    } else {
      matchedZone =
        zones.find((z) => z.isActive && z.pincodes.includes(cleanPin)) ?? null;
      if (!matchedZone) {
        serviceabilityError = `Delivery is not available for pincode ${cleanPin}. Try Pickup or a serviceable zone.`;
      } else {
        deliveryFeePaise = matchedZone.deliveryFeePaise;
        if (subtotalPaise < matchedZone.minOrderPaise) {
          serviceabilityError = `Minimum order for ${matchedZone.name} is ${formatInr(matchedZone.minOrderPaise)}.`;
        }
      }
    }
  }

  const grandTotalPaise = taxableSubtotalPaise + taxPaise + deliveryFeePaise;
  const isCheckoutAllowed =
    isAcceptingOrders &&
    cart.length > 0 &&
    serviceabilityError === null;

  return {
    subtotalPaise,
    discountPaise,
    taxableSubtotalPaise,
    taxBps,
    taxPaise,
    cgstPaise,
    sgstPaise,
    deliveryFeePaise,
    grandTotalPaise,
    appliedCoupon,
    couponError,
    matchedZone,
    serviceabilityError,
    isCheckoutAllowed,
  };
}
