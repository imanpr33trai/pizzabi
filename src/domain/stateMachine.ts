import type {
  CartItem,
  FulfillmentType,
  Order,
  OrderStatus,
  PizzaConfiguration,
  Product,
  UserRole,
} from '../types/pizzora';

export const CUSTOMER_TRACKING_STEPS: OrderStatus[] = [
  'PLACED',
  'ACCEPTED',
  'PREPARING',
  'READY',
  'OUT_FOR_DELIVERY',
  'COMPLETED',
];

export const ORDER_STATUS_LABELS: Record<OrderStatus, string> = {
  PLACED: 'Order Placed',
  ACCEPTED: 'Accepted',
  PREPARING: 'In the Oven',
  READY: 'Ready',
  OUT_FOR_DELIVERY: 'Out for Delivery',
  COMPLETED: 'Completed',
  CANCELLED: 'Cancelled',
};

/**
 * Exact parity with OrderStateMachine.kt KDS forward status progression.
 */
export function nextKdsStatus(
  current: OrderStatus,
  fulfillmentType: FulfillmentType
): OrderStatus | null {
  switch (current) {
    case 'PLACED':
      return 'ACCEPTED';
    case 'ACCEPTED':
      return 'PREPARING';
    case 'PREPARING':
      return 'READY';
    case 'READY':
      return fulfillmentType === 'DELIVERY' ? 'OUT_FOR_DELIVERY' : 'COMPLETED';
    case 'OUT_FOR_DELIVERY':
      return 'COMPLETED';
    default:
      return null;
  }
}

export function kdsActionLabel(
  current: OrderStatus,
  fulfillmentType: FulfillmentType
): string | null {
  const next = nextKdsStatus(current, fulfillmentType);
  if (!next) return null;
  switch (next) {
    case 'ACCEPTED':
      return 'Accept Ticket';
    case 'PREPARING':
      return 'Start Baking';
    case 'READY':
      return 'Mark Ready';
    case 'OUT_FOR_DELIVERY':
      return 'Dispatch Rider';
    case 'COMPLETED':
      return fulfillmentType === 'PICKUP' ? 'Handed Over' : 'Mark Delivered';
    default:
      return null;
  }
}

export function canCancelOrder(status: OrderStatus, role: UserRole): boolean {
  if (status === 'COMPLETED' || status === 'CANCELLED') return false;
  if (role === 'CUSTOMER') {
    return status === 'PLACED' || status === 'ACCEPTED';
  }
  return role === 'KITCHEN_STAFF' || role === 'OWNER';
}

export function isActiveOrderStatus(status: OrderStatus): boolean {
  return status !== 'COMPLETED' && status !== 'CANCELLED';
}

/**
 * Canonical sorted configuration fingerprint so identical customizations
 * merge into a single cart line item cleanly.
 */
export function canonicalConfigKey(
  productId: string,
  config: PizzaConfiguration
): string {
  const half = config.halfAndHalf
    ? {
        lId: config.halfAndHalf.leftProductId,
        lTop: [...config.halfAndHalf.leftToppingIds].sort(),
        rId: config.halfAndHalf.rightProductId,
        rTop: [...config.halfAndHalf.rightToppingIds].sort(),
      }
    : null;

  return JSON.stringify({
    productId,
    sizeId: config.sizeId ?? '',
    crustId: config.crustId ?? '',
    cheeseId: config.cheeseId ?? '',
    sauceId: config.sauceId ?? '',
    removed: [...config.removedStandardToppingIds].sort(),
    added: [...config.addedStandardToppingIds].sort(),
    extra: [...config.extraToppingIds].sort(),
    half,
    note: config.specialInstructions.trim(),
  });
}

export interface ReorderResult {
  items: CartItem[];
  warnings: string[];
}

/**
 * Reconciles a historical order against the current catalog for safe 1-tap Reorder.
 */
export function reconcileOrderForReorder(
  order: Order,
  products: Product[]
): ReorderResult {
  const items: CartItem[] = [];
  const warnings: string[] = [];

  order.items.forEach((line, idx) => {
    const product = products.find((p) => p.id === line.productId);
    if (!product || !product.isAvailable) {
      warnings.push(`"${line.productName}" is currently unavailable and was skipped.`);
      return;
    }

    const reconciledConfig: PizzaConfiguration = {
      ...line.config,
      removedStandardToppingIds: [...line.config.removedStandardToppingIds],
      addedStandardToppingIds: [...line.config.addedStandardToppingIds],
      extraToppingIds: [...line.config.extraToppingIds],
      halfAndHalf: line.config.halfAndHalf
        ? {
            ...line.config.halfAndHalf,
            leftToppingIds: [...line.config.halfAndHalf.leftToppingIds],
            rightToppingIds: [...line.config.halfAndHalf.rightToppingIds],
          }
        : null,
    };

    if (product.sizes.length > 0) {
      const matchedSize = product.sizes.find(
        (s) => s.id === reconciledConfig.sizeId && s.isAvailable
      );
      if (!matchedSize) {
        const fallback = product.sizes.find((s) => s.isAvailable);
        if (!fallback) {
          warnings.push(`No sizes are currently available for "${product.name}".`);
          return;
        }
        reconciledConfig.sizeId = fallback.id;
        warnings.push(`Size updated to ${fallback.label} for "${product.name}".`);
      }
    }

    if (product.crusts.length > 0 && reconciledConfig.crustId) {
      const matchedCrust = product.crusts.find(
        (c) => c.id === reconciledConfig.crustId && c.isAvailable
      );
      if (!matchedCrust) {
        const fallback = product.crusts.find((c) => c.isDefault && c.isAvailable) ??
          product.crusts.find((c) => c.isAvailable);
        reconciledConfig.crustId = fallback?.id;
        warnings.push(`Crust updated for "${product.name}" because the previous crust is out of stock.`);
      }
    }

    const availableExtraIds = new Set(
      product.extraToppings.filter((t) => t.isAvailable).map((t) => t.id)
    );
    const droppedExtras = reconciledConfig.extraToppingIds.filter(
      (id) => !availableExtraIds.has(id)
    );
    if (droppedExtras.length > 0) {
      reconciledConfig.extraToppingIds = reconciledConfig.extraToppingIds.filter((id) =>
        availableExtraIds.has(id)
      );
      warnings.push(
        `Removed ${droppedExtras.length} unavailable extra topping(s) on "${product.name}".`
      );
    }

    items.push({
      id: `cart_${Date.now()}_${idx}`,
      productId: product.id,
      quantity: line.quantity,
      config: reconciledConfig,
      addedAt: Date.now() + idx,
    });
  });

  return { items, warnings };
}
