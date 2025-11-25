package com.example.services;

import com.example.models.Order;
import com.example.models.OrderItem;
import com.example.models.User;
import com.example.repositories.OrderRepository;
import com.example.repositories.UserRepository;
import java.util.List;

public class OrderService {
    private OrderRepository orderRepository;
    private UserRepository userRepository;

    public OrderService(OrderRepository orderRepository, UserRepository userRepository) {
        this.orderRepository = orderRepository;
        this.userRepository = userRepository;
    }

    public Order createOrder(Long userId) {
        User user = userRepository.findById(userId);
        if (user == null) {
            throw new IllegalArgumentException("User not found");
        }

        Order order = new Order(null, user);
        return orderRepository.save(order);
    }

    public Order addItemToOrder(Long orderId, String productName, Integer quantity, Double price) {
        Order order = orderRepository.findById(orderId);
        if (order == null) {
            throw new IllegalArgumentException("Order not found");
        }

        OrderItem item = new OrderItem(null, productName, quantity, price);
        order.addItem(item);
        return orderRepository.save(order);
    }

    public Order getOrder(Long id) {
        Order order = orderRepository.findById(id);
        if (order == null) {
            throw new IllegalArgumentException("Order not found");
        }
        return order;
    }

    public List<Order> getUserOrders(Long userId) {
        User user = userRepository.findById(userId);
        if (user == null) {
            throw new IllegalArgumentException("User not found");
        }
        return orderRepository.findByUser(user);
    }

    public void cancelOrder(Long id) {
        orderRepository.delete(id);
    }
}

