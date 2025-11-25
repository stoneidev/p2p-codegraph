package com.example.models;

import java.util.List;
import java.util.ArrayList;

public class Order {
    private Long id;
    private User user;
    private List<OrderItem> items;
    private Double totalAmount;

    public Order() {
        this.items = new ArrayList<>();
    }

    public Order(Long id, User user) {
        this.id = id;
        this.user = user;
        this.items = new ArrayList<>();
        this.totalAmount = 0.0;
    }

    public void addItem(OrderItem item) {
        items.add(item);
        calculateTotal();
    }

    public void calculateTotal() {
        totalAmount = items.stream()
            .mapToDouble(OrderItem::getPrice)
            .sum();
    }

    public Long getId() {
        return id;
    }

    public User getUser() {
        return user;
    }

    public List<OrderItem> getItems() {
        return items;
    }

    public Double getTotalAmount() {
        return totalAmount;
    }
}

