package com.example.repositories;

import com.example.models.Order;
import com.example.models.User;
import java.util.List;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.Map;
import java.util.stream.Collectors;

public class OrderRepository {
    private Map<Long, Order> orders = new HashMap<>();
    private Long nextId = 1L;

    public Order save(Order order) {
        if (order.getId() == null) {
            orders.put(nextId, order);
            nextId++;
        } else {
            orders.put(order.getId(), order);
        }
        return order;
    }

    public Order findById(Long id) {
        return orders.get(id);
    }

    public List<Order> findAll() {
        return new ArrayList<>(orders.values());
    }

    public List<Order> findByUser(User user) {
        return orders.values().stream()
            .filter(order -> order.getUser().equals(user))
            .collect(Collectors.toList());
    }

    public void delete(Long id) {
        orders.remove(id);
    }
}

