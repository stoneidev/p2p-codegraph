package com.example.controllers;

import com.example.models.Order;
import com.example.services.OrderService;
import java.util.List;

public class OrderController {
    private OrderService orderService;

    public OrderController(OrderService orderService) {
        this.orderService = orderService;
    }

    public Order createOrder(Long userId) {
        try {
            return orderService.createOrder(userId);
        } catch (IllegalArgumentException e) {
            System.err.println("Error creating order: " + e.getMessage());
            return null;
        }
    }

    public Order addItem(Long orderId, String productName, Integer quantity, Double price) {
        try {
            return orderService.addItemToOrder(orderId, productName, quantity, price);
        } catch (IllegalArgumentException e) {
            System.err.println("Error adding item: " + e.getMessage());
            return null;
        }
    }

    public Order getOrder(Long id) {
        try {
            return orderService.getOrder(id);
        } catch (IllegalArgumentException e) {
            System.err.println("Error getting order: " + e.getMessage());
            return null;
        }
    }

    public List<Order> getUserOrders(Long userId) {
        try {
            return orderService.getUserOrders(userId);
        } catch (IllegalArgumentException e) {
            System.err.println("Error getting user orders: " + e.getMessage());
            return null;
        }
    }

    public void cancelOrder(Long id) {
        orderService.cancelOrder(id);
    }
}

