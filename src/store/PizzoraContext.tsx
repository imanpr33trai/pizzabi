import React, { createContext, useContext, useEffect, useMemo, useState } from 'react';
import {
  DEMO_ACCOUNTS,
  SEED_ADDRESSES,
  SEED_CATEGORIES,
  SEED_COUPONS,
  SEED_INVENTORY,
  SEED_LEDGER,
  SEED_ORDERS,
  SEED_PRODUCTS,
  SEED_SETTINGS,
  SEED_SLOTS,
  SEED_ZONES,
  SEED_AUDIT_LOGS,
} from '../data/seedCatalog';
import { computeItemUnitPrice, computeOrderQuote, MAX_PIZZA_QTY } from '../domain/pricing';
import {
  canCancelOrder,
  canonicalConfigKey,
  nextKdsStatus,
  ORDER_STATUS_LABELS,
  reconcileOrderForReorder,
} from '../domain/stateMachine';
import type {
  AppNotification,
  AuditLogEntry,
  CartItem,
  Category,
  Coupon,
  DeliveryZone,
  FulfillmentType,
  InventoryIngredient,
  InventoryLedgerEntry,
  InventoryReason,
  NavTab,
  NotificationPrefs,
  Order,
  OrderLineSnapshot,
  OrderQuote,
  OrderStatus,
  PaymentMethod,
  PizzaConfiguration,
  Product,
  RestaurantSettings,
  SavedAddress,
  ScheduledSlot,
  ScheduleType,
  UserAccount,
  UserRole,
} from '../types/pizzora';

const STORAGE_KEY = 'pizzora_web_state_v1';

interface PersistedState {
  theme: 'dark' | 'light';
  currentUser: UserAccount;
  settings: RestaurantSettings;
  categories: Category[];
  products: Product[];
  coupons: Coupon[];
  zones: DeliveryZone[];
  slots: ScheduledSlot[];
  addresses: SavedAddress[];
  cart: CartItem[];
  fulfillmentType: FulfillmentType;
  scheduleType: ScheduleType;
  selectedSlotId: string | null;
  selectedAddressId: string | null;
  manualPincode: string;
  appliedCouponCode: string | null;
  paymentMethod: PaymentMethod;
  orders: Order[];
  inventory: InventoryIngredient[];
  ledger: InventoryLedgerEntry[];
  notifications: AppNotification[];
  notificationPrefs: NotificationPrefs;
  auditLogs: AuditLogEntry[];
}

function createInitialState(): PersistedState {
  const defaultNotifications: AppNotification[] = [
    {
      id: 'notif_1',
      recipientRole: 'CUSTOMER',
      title: 'Order PZR-1041 is in the oven',
      body: 'Chef Vikram started baking your Diavola Pepperoni & Garlic Knots.',
      orderId: 'ord_seed_1041',
      createdAt: Date.now() - 3 * 60 * 1000,
      isRead: false,
    },
    {
      id: 'notif_2',
      recipientRole: 'KITCHEN_STAFF',
      title: 'New pickup order PZR-1040',
      body: '1x Basil Pesto & Pugliese Burrata awaiting kitchen acceptance.',
      orderId: 'ord_seed_1040',
      createdAt: Date.now() - 3 * 60 * 1000,
      isRead: false,
    },
    {
      id: 'notif_3',
      recipientRole: 'OWNER',
      title: 'Low stock alert: Fresh Pugliese Burrata',
      body: 'Stock at 11 pcs (below threshold of 12 pcs).',
      createdAt: Date.now() - 25 * 60 * 1000,
      isRead: false,
    },
  ];

  return {
    theme: 'dark',
    currentUser: DEMO_ACCOUNTS[0],
    settings: SEED_SETTINGS,
    categories: SEED_CATEGORIES,
    products: SEED_PRODUCTS,
    coupons: SEED_COUPONS,
    zones: SEED_ZONES,
    slots: SEED_SLOTS,
    addresses: SEED_ADDRESSES,
    cart: [],
    fulfillmentType: 'DELIVERY',
    scheduleType: 'ASAP',
    selectedSlotId: SEED_SLOTS[1]?.id ?? null,
    selectedAddressId: SEED_ADDRESSES[0]?.id ?? null,
    manualPincode: SEED_ADDRESSES[0]?.pincode ?? '560038',
    appliedCouponCode: null,
    paymentMethod: 'ONLINE_RAZORPAY',
    orders: SEED_ORDERS,
    inventory: SEED_INVENTORY,
    ledger: SEED_LEDGER,
    notifications: defaultNotifications,
    notificationPrefs: {
      orderUpdates: true,
      kitchenChime: true,
      promotionalOffers: false,
    },
    auditLogs: SEED_AUDIT_LOGS,
  };
}

function loadState(): PersistedState {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return createInitialState();
    const parsed = JSON.parse(raw) as Partial<PersistedState>;
    const base = createInitialState();
    return {
      ...base,
      ...parsed,
      settings: { ...base.settings, ...(parsed.settings ?? {}) },
      notificationPrefs: { ...base.notificationPrefs, ...(parsed.notificationPrefs ?? {}) },
    };
  } catch {
    return createInitialState();
  }
}

export interface ToastMessage {
  id: string;
  message: string;
  tone: 'neutral' | 'success' | 'error';
  actionLabel?: string;
  onAction?: () => void;
}

interface PizzoraContextValue {
  state: PersistedState;
  activeTab: NavTab;
  setActiveTab: (tab: NavTab) => void;
  quote: OrderQuote;
  toast: ToastMessage | null;
  dismissToast: () => void;
  showToast: (
    message: string,
    tone?: ToastMessage['tone'],
    actionLabel?: string,
    onAction?: () => void
  ) => void;
  toggleTheme: () => void;
  switchRoleAccount: (role: UserRole) => void;
  signInCustomAccount: (account: Omit<UserAccount, 'id'>) => void;
  verifyCurrentEmail: () => void;
  addToCart: (productId: string, config: PizzaConfiguration, quantity: number) => void;
  updateCartItemConfig: (
    cartItemId: string,
    config: PizzaConfiguration,
    quantity: number
  ) => void;
  updateCartItemQty: (cartItemId: string, delta: number) => void;
  removeCartItem: (cartItemId: string) => void;
  clearCart: () => void;
  setFulfillmentType: (type: FulfillmentType) => void;
  setScheduleType: (type: ScheduleType) => void;
  setSelectedSlotId: (id: string | null) => void;
  setSelectedAddressId: (id: string | null) => void;
  setManualPincode: (pin: string) => void;
  applyCouponCode: (code: string | null) => void;
  setPaymentMethod: (method: PaymentMethod) => void;
  placeOrder: (razorpayPaymentId?: string) => Order | null;
  advanceKdsOrder: (orderId: string) => void;
  toggleOrderPriority: (orderId: string) => void;
  cancelOrder: (orderId: string) => void;
  reorderIntoCart: (orderId: string) => void;
  saveAddress: (addr: Omit<SavedAddress, 'id'> & { id?: string }) => void;
  deleteAddress: (id: string) => void;
  markNotificationRead: (id: string) => void;
  markAllNotificationsRead: () => void;
  updateNotificationPrefs: (prefs: Partial<NotificationPrefs>) => void;
  toggleStoreOpen: () => void;
  updateTaxBps: (taxBps: number) => void;
  toggleProductAvailability: (productId: string) => void;
  updateProductPrice: (productId: string, sizeId: string | null, newPricePaise: number) => void;
  addProduct: (product: Product) => void;
  adjustInventory: (
    ingredientId: string,
    deltaQty: number,
    reason: InventoryReason,
    note: string
  ) => void;
  toggleCouponActive: (couponId: string) => void;
  createCoupon: (coupon: Omit<Coupon, 'id'>) => void;
  toggleZoneActive: (zoneId: string) => void;
  updateZoneFee: (zoneId: string, feePaise: number) => void;
  toggleSlotActive: (slotId: string) => void;
  resetDemoData: () => void;
}

const PizzoraContext = createContext<PizzoraContextValue | null>(null);

export const PizzoraProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [state, setState] = useState<PersistedState>(() => loadState());
  const [activeTab, setActiveTab] = useState<NavTab>('menu');
  const [toast, setToast] = useState<ToastMessage | null>(null);

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    } catch {
      // Ignore quota failures
    }
  }, [state]);

  useEffect(() => {
    const root = document.documentElement;
    if (state.theme === 'dark') {
      root.classList.add('dark');
      document.body.className =
        'bg-[#121110] text-[#F7F2EC] antialiased selection:bg-[#EF644F]/30 selection:text-[#F7F2EC]';
    } else {
      root.classList.remove('dark');
      document.body.className =
        'bg-[#FFF9F3] text-[#1E1916] antialiased selection:bg-[#C83E2B]/20 selection:text-[#1E1916]';
    }
  }, [state.theme]);

  const showToast = (
    message: string,
    tone: ToastMessage['tone'] = 'neutral',
    actionLabel?: string,
    onAction?: () => void
  ) => {
    const id = `toast_${Date.now()}`;
    setToast({ id, message, tone, actionLabel, onAction });
  };

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => {
      setToast((prev) => (prev?.id === toast.id ? null : prev));
    }, 4500);
    return () => window.clearTimeout(timer);
  }, [toast]);

  const selectedAddress = useMemo(
    () => state.addresses.find((a) => a.id === state.selectedAddressId) ?? null,
    [state.addresses, state.selectedAddressId]
  );

  const effectivePincode =
    state.fulfillmentType === 'DELIVERY'
      ? selectedAddress?.pincode || state.manualPincode
      : '';

  const quote = useMemo(
    () =>
      computeOrderQuote({
        cart: state.cart,
        products: state.products,
        coupons: state.coupons,
        zones: state.zones,
        couponCode: state.appliedCouponCode,
        fulfillmentType: state.fulfillmentType,
        pincode: effectivePincode,
        taxBps: state.settings.taxBps,
        isAcceptingOrders: state.settings.isAcceptingOrders,
      }),
    [
      state.cart,
      state.products,
      state.coupons,
      state.zones,
      state.appliedCouponCode,
      state.fulfillmentType,
      effectivePincode,
      state.settings.taxBps,
      state.settings.isAcceptingOrders,
    ]
  );

  const toggleTheme = () => {
    setState((prev) => ({ ...prev, theme: prev.theme === 'dark' ? 'light' : 'dark' }));
  };

  const switchRoleAccount = (role: UserRole) => {
    const preset = DEMO_ACCOUNTS.find((a) => a.role === role) ?? DEMO_ACCOUNTS[0];
    setState((prev) => ({ ...prev, currentUser: preset }));
    if (role === 'KITCHEN_STAFF') {
      setActiveTab('kds');
    } else if (role === 'OWNER') {
      setActiveTab('owner');
    } else if (activeTab === 'kds' || activeTab === 'owner') {
      setActiveTab('menu');
    }
    showToast(`Switched workspace to ${preset.name} (${role.replace('_', ' ')})`, 'neutral');
  };

  const signInCustomAccount = (account: Omit<UserAccount, 'id'>) => {
    const created: UserAccount = { ...account, id: `usr_${Date.now()}` };
    setState((prev) => ({ ...prev, currentUser: created }));
    showToast(`Signed in as ${created.name}`, 'success');
  };

  const verifyCurrentEmail = () => {
    setState((prev) => ({
      ...prev,
      currentUser: { ...prev.currentUser, emailVerified: true },
    }));
    showToast('Email verification completed.', 'success');
  };

  const addToCart = (productId: string, config: PizzaConfiguration, quantity: number) => {
    const qty = Math.max(1, Math.min(MAX_PIZZA_QTY, quantity));
    const key = canonicalConfigKey(productId, config);

    setState((prev) => {
      const existingIdx = prev.cart.findIndex(
        (c) => canonicalConfigKey(c.productId, c.config) === key
      );
      if (existingIdx >= 0) {
        const updated = [...prev.cart];
        updated[existingIdx] = {
          ...updated[existingIdx],
          quantity: Math.min(MAX_PIZZA_QTY, updated[existingIdx].quantity + qty),
        };
        return { ...prev, cart: updated };
      }
      return {
        ...prev,
        cart: [
          ...prev.cart,
          {
            id: `cart_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
            productId,
            quantity: qty,
            config,
            addedAt: Date.now(),
          },
        ],
      };
    });

    const prod = state.products.find((p) => p.id === productId);
    showToast(`${prod?.name ?? 'Item'} added to cart`, 'success', 'View Cart', () =>
      setActiveTab('cart')
    );
  };

  const updateCartItemConfig = (
    cartItemId: string,
    config: PizzaConfiguration,
    quantity: number
  ) => {
    const qty = Math.max(1, Math.min(MAX_PIZZA_QTY, quantity));
    setState((prev) => ({
      ...prev,
      cart: prev.cart.map((c) => (c.id === cartItemId ? { ...c, config, quantity: qty } : c)),
    }));
    showToast('Cart item customization updated', 'success');
  };

  const updateCartItemQty = (cartItemId: string, delta: number) => {
    setState((prev) => {
      const target = prev.cart.find((c) => c.id === cartItemId);
      if (!target) return prev;
      const nextQty = target.quantity + delta;
      if (nextQty <= 0) {
        return { ...prev, cart: prev.cart.filter((c) => c.id !== cartItemId) };
      }
      return {
        ...prev,
        cart: prev.cart.map((c) =>
          c.id === cartItemId ? { ...c, quantity: Math.min(MAX_PIZZA_QTY, nextQty) } : c
        ),
      };
    });
  };

  const removeCartItem = (cartItemId: string) => {
    const removed = state.cart.find((c) => c.id === cartItemId);
    if (!removed) return;
    setState((prev) => ({
      ...prev,
      cart: prev.cart.filter((c) => c.id !== cartItemId),
    }));
    const prod = state.products.find((p) => p.id === removed.productId);
    showToast(`Removed ${prod?.name ?? 'item'} from cart`, 'neutral', 'Undo', () => {
      setState((prev) => ({ ...prev, cart: [...prev.cart, removed] }));
    });
  };

  const clearCart = () => {
    setState((prev) => ({ ...prev, cart: [], appliedCouponCode: null }));
    showToast('Cart cleared', 'neutral');
  };

  const setFulfillmentType = (fulfillmentType: FulfillmentType) => {
    setState((prev) => ({ ...prev, fulfillmentType }));
  };

  const setScheduleType = (scheduleType: ScheduleType) => {
    setState((prev) => ({ ...prev, scheduleType }));
  };

  const setSelectedSlotId = (selectedSlotId: string | null) => {
    setState((prev) => ({ ...prev, selectedSlotId }));
  };

  const setSelectedAddressId = (selectedAddressId: string | null) => {
    setState((prev) => {
      const addr = prev.addresses.find((a) => a.id === selectedAddressId);
      return {
        ...prev,
        selectedAddressId,
        manualPincode: addr?.pincode ?? prev.manualPincode,
      };
    });
  };

  const setManualPincode = (manualPincode: string) => {
    setState((prev) => ({ ...prev, manualPincode }));
  };

  const applyCouponCode = (code: string | null) => {
    setState((prev) => ({ ...prev, appliedCouponCode: code ? code.trim().toUpperCase() : null }));
  };

  const setPaymentMethod = (paymentMethod: PaymentMethod) => {
    setState((prev) => ({ ...prev, paymentMethod }));
  };

  const placeOrder = (razorpayPaymentId?: string): Order | null => {
    if (!quote.isCheckoutAllowed) {
      showToast(quote.serviceabilityError ?? 'Checkout cannot proceed right now.', 'error');
      return null;
    }
    if (state.fulfillmentType === 'DELIVERY' && !selectedAddress) {
      showToast('Please select or create a delivery address.', 'error');
      return null;
    }
    const slot =
      state.scheduleType === 'SCHEDULED'
        ? state.slots.find((s) => s.id === state.selectedSlotId) ?? null
        : null;
    if (state.scheduleType === 'SCHEDULED' && (!slot || slot.bookedCount >= slot.maxCapacity)) {
      showToast('Please select an available scheduled slot.', 'error');
      return null;
    }

    const orderNum = `PZR-${1042 + state.orders.length}`;
    const timestamp = Date.now();

    const lineSnapshots: OrderLineSnapshot[] = state.cart.map((item, idx) => {
      const prod = state.products.find((p) => p.id === item.productId)!;
      const unit = computeItemUnitPrice(prod, item.config, state.products);
      return {
        id: `ol_${timestamp}_${idx}`,
        productId: prod.id,
        productName: prod.name,
        isVeg: prod.isVeg,
        quantity: item.quantity,
        unitPricePaise: unit.unitPricePaise,
        lineTotalPaise: unit.unitPricePaise * item.quantity,
        summaryText: unit.summaryText,
        config: item.config,
        priceBreakdown: unit.breakdown,
      };
    });

    const newOrder: Order = {
      id: `ord_${timestamp}`,
      orderNumber: orderNum,
      customerId: state.currentUser.id,
      customerName:
        state.fulfillmentType === 'DELIVERY' && selectedAddress
          ? selectedAddress.recipientName
          : state.currentUser.name,
      customerPhone:
        state.fulfillmentType === 'DELIVERY' && selectedAddress
          ? selectedAddress.phone
          : state.currentUser.phone,
      status: 'PLACED',
      fulfillmentType: state.fulfillmentType,
      scheduleType: state.scheduleType,
      scheduledSlotId: slot?.id ?? null,
      scheduledSlotLabel: slot?.label ?? null,
      deliveryAddress: state.fulfillmentType === 'DELIVERY' ? selectedAddress : null,
      paymentMethod: state.paymentMethod,
      paymentStatus:
        state.paymentMethod === 'ONLINE_RAZORPAY' ? 'CAPTURED' : 'COD_PENDING',
      razorpayPaymentId:
        state.paymentMethod === 'ONLINE_RAZORPAY'
          ? razorpayPaymentId ?? `pay_PZR${Math.floor(100000 + Math.random() * 899999)}`
          : undefined,
      couponCode: quote.appliedCoupon?.code ?? null,
      subtotalPaise: quote.subtotalPaise,
      discountPaise: quote.discountPaise,
      taxPaise: quote.taxPaise,
      cgstPaise: quote.cgstPaise,
      sgstPaise: quote.sgstPaise,
      deliveryFeePaise: quote.deliveryFeePaise,
      grandTotalPaise: quote.grandTotalPaise,
      isPriority: false,
      items: lineSnapshots,
      createdAt: timestamp,
      updatedAt: timestamp,
      statusHistory: [
        {
          status: 'PLACED',
          timestamp,
          actorRole: state.currentUser.role,
        },
      ],
    };

    // Deduct inventory atomically & record ledger
    setState((prev) => {
      const usageMap = new Map<string, number>();
      for (const item of prev.cart) {
        const prod = prev.products.find((p) => p.id === item.productId);
        if (!prod) continue;
        for (const rec of prod.recipeIngredients) {
          usageMap.set(
            rec.ingredientId,
            (usageMap.get(rec.ingredientId) ?? 0) + rec.unitsPerItem * item.quantity
          );
        }
      }

      const newLedgerEntries: InventoryLedgerEntry[] = [];
      const nextInventory = prev.inventory.map((ing) => {
        const used = usageMap.get(ing.id) ?? 0;
        if (used <= 0) return ing;
        newLedgerEntries.push({
          id: `led_${timestamp}_${ing.id}`,
          ingredientId: ing.id,
          ingredientName: ing.name,
          deltaQty: -used,
          reason: 'ORDER_COMMIT',
          orderNumber: orderNum,
          actorName: 'Checkout System',
          note: `Committed for ${orderNum}`,
          createdAt: timestamp,
        });
        return {
          ...ing,
          stockQty: Math.max(0, ing.stockQty - used),
          updatedAt: timestamp,
        };
      });

      const nextSlots =
        slot !== null
          ? prev.slots.map((s) =>
              s.id === slot.id ? { ...s, bookedCount: s.bookedCount + 1 } : s
            )
          : prev.slots;

      const customerNotif: AppNotification = {
        id: `notif_${timestamp}_cust`,
        recipientRole: 'CUSTOMER',
        title: `Order ${orderNum} confirmed`,
        body: `Your order has been sent to the wood-fired kitchen.`,
        orderId: newOrder.id,
        createdAt: timestamp,
        isRead: false,
      };

      const kdsNotif: AppNotification = {
        id: `notif_${timestamp}_kds`,
        recipientRole: 'KITCHEN_STAFF',
        title: `New ticket ${orderNum}`,
        body: `${lineSnapshots.length} item(s) · ${newOrder.fulfillmentType}`,
        orderId: newOrder.id,
        createdAt: timestamp,
        isRead: false,
      };

      return {
        ...prev,
        orders: [newOrder, ...prev.orders],
        cart: [],
        appliedCouponCode: null,
        inventory: nextInventory,
        ledger: [...newLedgerEntries, ...prev.ledger],
        slots: nextSlots,
        notifications: [customerNotif, kdsNotif, ...prev.notifications],
        auditLogs: [
          {
            id: `aud_${timestamp}`,
            actorRole: prev.currentUser.role,
            actorName: prev.currentUser.name,
            action: 'ORDER_PLACED',
            target: orderNum,
            detail: `Placed ${newOrder.fulfillmentType} order (${newOrder.paymentMethod})`,
            createdAt: timestamp,
          },
          ...prev.auditLogs,
        ],
      };
    });

    showToast(`Order ${orderNum} placed successfully!`, 'success');
    setActiveTab('orders');
    return newOrder;
  };

  const advanceKdsOrder = (orderId: string) => {
    setState((prev) => {
      const target = prev.orders.find((o) => o.id === orderId);
      if (!target) return prev;
      const nextStatus = nextKdsStatus(target.status, target.fulfillmentType);
      if (!nextStatus) return prev;
      const now = Date.now();

      const updatedOrders = prev.orders.map((o) => {
        if (o.id !== orderId) return o;
        const nextPaymentStatus =
          nextStatus === 'COMPLETED' && o.paymentStatus === 'COD_PENDING'
            ? 'COD_COLLECTED'
            : o.paymentStatus;
        return {
          ...o,
          status: nextStatus,
          paymentStatus: nextPaymentStatus,
          updatedAt: now,
          statusHistory: [
            ...o.statusHistory,
            {
              status: nextStatus,
              timestamp: now,
              actorRole: prev.currentUser.role,
            },
          ],
        };
      });

      const notif: AppNotification = {
        id: `notif_${now}_kds_adv`,
        recipientRole: 'CUSTOMER',
        title: `${target.orderNumber} · ${ORDER_STATUS_LABELS[nextStatus]}`,
        body: `Your order status is now ${ORDER_STATUS_LABELS[nextStatus]}.`,
        orderId: target.id,
        createdAt: now,
        isRead: false,
      };

      const audit: AuditLogEntry = {
        id: `aud_${now}`,
        actorRole: prev.currentUser.role,
        actorName: prev.currentUser.name,
        action: 'ORDER_STATUS_CHANGE',
        target: target.orderNumber,
        detail: `${target.status} -> ${nextStatus}`,
        createdAt: now,
      };

      return {
        ...prev,
        orders: updatedOrders,
        notifications: [notif, ...prev.notifications],
        auditLogs: [audit, ...prev.auditLogs],
      };
    });
  };

  const toggleOrderPriority = (orderId: string) => {
    setState((prev) => ({
      ...prev,
      orders: prev.orders.map((o) =>
        o.id === orderId ? { ...o, isPriority: !o.isPriority } : o
      ),
    }));
  };

  const cancelOrder = (orderId: string) => {
    const order = state.orders.find((o) => o.id === orderId);
    if (!order) return;
    if (!canCancelOrder(order.status, state.currentUser.role)) {
      showToast('This order can no longer be cancelled by your role.', 'error');
      return;
    }

    const now = Date.now();
    setState((prev) => {
      const restoreMap = new Map<string, number>();
      for (const line of order.items) {
        const prod = prev.products.find((p) => p.id === line.productId);
        if (!prod) continue;
        for (const rec of prod.recipeIngredients) {
          restoreMap.set(
            rec.ingredientId,
            (restoreMap.get(rec.ingredientId) ?? 0) + rec.unitsPerItem * line.quantity
          );
        }
      }

      const restoreEntries: InventoryLedgerEntry[] = [];
      const nextInventory = prev.inventory.map((ing) => {
        const addBack = restoreMap.get(ing.id) ?? 0;
        if (addBack <= 0) return ing;
        restoreEntries.push({
          id: `led_${now}_restore_${ing.id}`,
          ingredientId: ing.id,
          ingredientName: ing.name,
          deltaQty: addBack,
          reason: 'ORDER_CANCEL_RESTORE',
          orderNumber: order.orderNumber,
          actorName: prev.currentUser.name,
          note: `Restored from cancelled ${order.orderNumber}`,
          createdAt: now,
        });
        return { ...ing, stockQty: ing.stockQty + addBack, updatedAt: now };
      });

      const nextOrders = prev.orders.map((o) => {
        if (o.id !== orderId) return o;
        return {
          ...o,
          status: 'CANCELLED' as OrderStatus,
          paymentStatus: o.paymentStatus === 'CAPTURED' ? ('REFUNDED' as const) : o.paymentStatus,
          updatedAt: now,
          statusHistory: [
            ...o.statusHistory,
            {
              status: 'CANCELLED' as OrderStatus,
              timestamp: now,
              actorRole: prev.currentUser.role,
            },
          ],
        };
      });

      const refundMsg =
        order.paymentStatus === 'CAPTURED'
          ? ' Online payment refund has been initiated.'
          : '';

      const notif: AppNotification = {
        id: `notif_${now}_cancel`,
        recipientRole: 'ALL',
        title: `Order ${order.orderNumber} cancelled`,
        body: `Cancelled by ${prev.currentUser.name}.${refundMsg}`,
        orderId: order.id,
        createdAt: now,
        isRead: false,
      };

      const audit: AuditLogEntry = {
        id: `aud_${now}`,
        actorRole: prev.currentUser.role,
        actorName: prev.currentUser.name,
        action: 'ORDER_CANCELLED',
        target: order.orderNumber,
        detail: `Cancelled from ${order.status}.${refundMsg}`,
        createdAt: now,
      };

      return {
        ...prev,
        orders: nextOrders,
        inventory: nextInventory,
        ledger: [...restoreEntries, ...prev.ledger],
        notifications: [notif, ...prev.notifications],
        auditLogs: [audit, ...prev.auditLogs],
      };
    });

    showToast(`Order ${order.orderNumber} cancelled`, 'neutral');
  };

  const reorderIntoCart = (orderId: string) => {
    const order = state.orders.find((o) => o.id === orderId);
    if (!order) return;
    const { items, warnings } = reconcileOrderForReorder(order, state.products);
    if (items.length === 0) {
      showToast(warnings[0] ?? 'None of those items are currently available.', 'error');
      return;
    }

    setState((prev) => ({
      ...prev,
      cart: items,
    }));

    if (warnings.length > 0) {
      showToast(`Cart loaded with updates: ${warnings[0]}`, 'neutral');
    } else {
      showToast(`Loaded ${items.length} item(s) from ${order.orderNumber} into cart`, 'success');
    }
    setActiveTab('cart');
  };

  const saveAddress = (addr: Omit<SavedAddress, 'id'> & { id?: string }) => {
    setState((prev) => {
      const id = addr.id ?? `addr_${Date.now()}`;
      const record: SavedAddress = { ...addr, id };
      let nextList = prev.addresses.some((a) => a.id === id)
        ? prev.addresses.map((a) => (a.id === id ? record : a))
        : [...prev.addresses, record];
      if (record.isDefault) {
        nextList = nextList.map((a) => ({ ...a, isDefault: a.id === id }));
      }
      return {
        ...prev,
        addresses: nextList,
        selectedAddressId: id,
        manualPincode: record.pincode,
      };
    });
    showToast('Address saved', 'success');
  };

  const deleteAddress = (id: string) => {
    setState((prev) => {
      const next = prev.addresses.filter((a) => a.id !== id);
      const nextSelected =
        prev.selectedAddressId === id ? (next[0]?.id ?? null) : prev.selectedAddressId;
      return {
        ...prev,
        addresses: next,
        selectedAddressId: nextSelected,
      };
    });
    showToast('Address deleted', 'neutral');
  };

  const markNotificationRead = (id: string) => {
    setState((prev) => ({
      ...prev,
      notifications: prev.notifications.map((n) => (n.id === id ? { ...n, isRead: true } : n)),
    }));
  };

  const markAllNotificationsRead = () => {
    setState((prev) => ({
      ...prev,
      notifications: prev.notifications.map((n) => ({ ...n, isRead: true })),
    }));
  };

  const updateNotificationPrefs = (prefs: Partial<NotificationPrefs>) => {
    setState((prev) => ({
      ...prev,
      notificationPrefs: { ...prev.notificationPrefs, ...prefs },
    }));
    showToast('Notification preferences updated', 'success');
  };

  const toggleStoreOpen = () => {
    setState((prev) => {
      const nextOpen = !prev.settings.isAcceptingOrders;
      const now = Date.now();
      return {
        ...prev,
        settings: { ...prev.settings, isAcceptingOrders: nextOpen },
        auditLogs: [
          {
            id: `aud_${now}`,
            actorRole: prev.currentUser.role,
            actorName: prev.currentUser.name,
            action: 'STORE_STATUS_TOGGLE',
            target: 'Kitchen Intake',
            detail: nextOpen ? 'Reopened online ordering' : 'Paused new online orders',
            createdAt: now,
          },
          ...prev.auditLogs,
        ],
      };
    });
  };

  const updateTaxBps = (taxBps: number) => {
    setState((prev) => ({
      ...prev,
      settings: { ...prev.settings, taxBps: Math.max(0, Math.min(2800, taxBps)) },
    }));
    showToast('GST tax rate updated', 'success');
  };

  const toggleProductAvailability = (productId: string) => {
    setState((prev) => {
      const target = prev.products.find((p) => p.id === productId);
      const now = Date.now();
      return {
        ...prev,
        products: prev.products.map((p) =>
          p.id === productId ? { ...p, isAvailable: !p.isAvailable } : p
        ),
        auditLogs: target
          ? [
              {
                id: `aud_${now}`,
                actorRole: prev.currentUser.role,
                actorName: prev.currentUser.name,
                action: 'CATALOG_AVAILABILITY',
                target: target.name,
                detail: target.isAvailable ? 'Marked 86d / Out of Stock' : 'Marked Available',
                createdAt: now,
              },
              ...prev.auditLogs,
            ]
          : prev.auditLogs,
      };
    });
  };

  const updateProductPrice = (
    productId: string,
    sizeId: string | null,
    newPricePaise: number
  ) => {
    const safePrice = Math.max(100, Math.round(newPricePaise));
    setState((prev) => ({
      ...prev,
      products: prev.products.map((p) => {
        if (p.id !== productId) return p;
        if (!sizeId) return { ...p, basePricePaise: safePrice };
        return {
          ...p,
          sizes: p.sizes.map((s) =>
            s.id === sizeId ? { ...s, basePricePaise: safePrice } : s
          ),
        };
      }),
    }));
    showToast('Menu pricing updated', 'success');
  };

  const addProduct = (product: Product) => {
    setState((prev) => ({
      ...prev,
      products: [...prev.products, product],
    }));
    showToast(`Added "${product.name}" to menu`, 'success');
  };

  const adjustInventory = (
    ingredientId: string,
    deltaQty: number,
    reason: InventoryReason,
    note: string
  ) => {
    const now = Date.now();
    setState((prev) => {
      const target = prev.inventory.find((i) => i.id === ingredientId);
      if (!target) return prev;
      const nextQty = Math.max(0, target.stockQty + deltaQty);
      const actualDelta = nextQty - target.stockQty;
      const entry: InventoryLedgerEntry = {
        id: `led_${now}`,
        ingredientId,
        ingredientName: target.name,
        deltaQty: actualDelta,
        reason,
        actorName: prev.currentUser.name,
        note: note.trim() || reason,
        createdAt: now,
      };
      return {
        ...prev,
        inventory: prev.inventory.map((i) =>
          i.id === ingredientId ? { ...i, stockQty: nextQty, updatedAt: now } : i
        ),
        ledger: [entry, ...prev.ledger],
        auditLogs: [
          {
            id: `aud_${now}`,
            actorRole: prev.currentUser.role,
            actorName: prev.currentUser.name,
            action: 'INVENTORY_ADJUST',
            target: target.name,
            detail: `${actualDelta >= 0 ? '+' : ''}${actualDelta} ${target.unit} (${reason})`,
            createdAt: now,
          },
          ...prev.auditLogs,
        ],
      };
    });
    showToast('Inventory stock updated', 'success');
  };

  const toggleCouponActive = (couponId: string) => {
    setState((prev) => ({
      ...prev,
      coupons: prev.coupons.map((c) =>
        c.id === couponId ? { ...c, isActive: !c.isActive } : c
      ),
    }));
  };

  const createCoupon = (coupon: Omit<Coupon, 'id'>) => {
    setState((prev) => ({
      ...prev,
      coupons: [...prev.coupons, { ...coupon, id: `cpn_${Date.now()}` }],
    }));
    showToast(`Coupon ${coupon.code} created`, 'success');
  };

  const toggleZoneActive = (zoneId: string) => {
    setState((prev) => ({
      ...prev,
      zones: prev.zones.map((z) => (z.id === zoneId ? { ...z, isActive: !z.isActive } : z)),
    }));
  };

  const updateZoneFee = (zoneId: string, feePaise: number) => {
    setState((prev) => ({
      ...prev,
      zones: prev.zones.map((z) =>
        z.id === zoneId ? { ...z, deliveryFeePaise: Math.max(0, feePaise) } : z
      ),
    }));
    showToast('Delivery zone fee updated', 'success');
  };

  const toggleSlotActive = (slotId: string) => {
    setState((prev) => ({
      ...prev,
      slots: prev.slots.map((s) => (s.id === slotId ? { ...s, isActive: !s.isActive } : s)),
    }));
  };

  const resetDemoData = () => {
    const fresh = createInitialState();
    setState(fresh);
    setActiveTab('menu');
    showToast('Restored PIZZORA demo workspace', 'neutral');
  };

  return (
    <PizzoraContext.Provider
      value={{
        state,
        activeTab,
        setActiveTab,
        quote,
        toast,
        dismissToast: () => setToast(null),
        showToast,
        toggleTheme,
        switchRoleAccount,
        signInCustomAccount,
        verifyCurrentEmail,
        addToCart,
        updateCartItemConfig,
        updateCartItemQty,
        removeCartItem,
        clearCart,
        setFulfillmentType,
        setScheduleType,
        setSelectedSlotId,
        setSelectedAddressId,
        setManualPincode,
        applyCouponCode,
        setPaymentMethod,
        placeOrder,
        advanceKdsOrder,
        toggleOrderPriority,
        cancelOrder,
        reorderIntoCart,
        saveAddress,
        deleteAddress,
        markNotificationRead,
        markAllNotificationsRead,
        updateNotificationPrefs,
        toggleStoreOpen,
        updateTaxBps,
        toggleProductAvailability,
        updateProductPrice,
        addProduct,
        adjustInventory,
        toggleCouponActive,
        createCoupon,
        toggleZoneActive,
        updateZoneFee,
        toggleSlotActive,
        resetDemoData,
      }}
    >
      {children}
    </PizzoraContext.Provider>
  );
};

export function usePizzora(): PizzoraContextValue {
  const ctx = useContext(PizzoraContext);
  if (!ctx) throw new Error('usePizzora must be used inside PizzoraProvider');
  return ctx;
}
