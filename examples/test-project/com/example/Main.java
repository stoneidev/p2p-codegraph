package com.example;

import com.example.controllers.UserController;
import com.example.controllers.OrderController;
import com.example.services.UserService;
import com.example.services.OrderService;
import com.example.repositories.UserRepository;
import com.example.repositories.OrderRepository;
import com.example.models.User;
import com.example.models.Order;

public class Main {
    public static void main(String[] args) {
        // Initialize repositories
        UserRepository userRepository = new UserRepository();
        OrderRepository orderRepository = new OrderRepository();

        // Initialize services
        UserService userService = new UserService(userRepository);
        OrderService orderService = new OrderService(orderRepository, userRepository);

        // Initialize controllers
        UserController userController = new UserController(userService);
        OrderController orderController = new OrderController(orderService);

        // Create users
        User user1 = userController.create("John Doe", "john@example.com");
        User user2 = userController.create("Jane Smith", "jane@example.com");

        System.out.println("Created users:");
        System.out.println("- " + user1.getName() + " (" + user1.getEmail() + ")");
        System.out.println("- " + user2.getName() + " (" + user2.getEmail() + ")");

        // Create order
        Order order = orderController.createOrder(user1.getId());
        orderController.addItem(order.getId(), "Laptop", 1, 1200.00);
        orderController.addItem(order.getId(), "Mouse", 2, 25.00);

        System.out.println("\nCreated order for " + user1.getName());
        System.out.println("Total: $" + order.getTotalAmount());
    }
}

