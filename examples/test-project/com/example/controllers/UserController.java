package com.example.controllers;

import com.example.models.User;
import com.example.services.UserService;
import java.util.List;

public class UserController {
    private UserService userService;

    public UserController(UserService userService) {
        this.userService = userService;
    }

    public User create(String name, String email) {
        try {
            return userService.createUser(name, email);
        } catch (IllegalArgumentException e) {
            System.err.println("Error creating user: " + e.getMessage());
            return null;
        }
    }

    public User get(Long id) {
        try {
            return userService.getUser(id);
        } catch (IllegalArgumentException e) {
            System.err.println("Error getting user: " + e.getMessage());
            return null;
        }
    }

    public List<User> list() {
        return userService.getAllUsers();
    }

    public User update(Long id, String name, String email) {
        try {
            return userService.updateUser(id, name, email);
        } catch (IllegalArgumentException e) {
            System.err.println("Error updating user: " + e.getMessage());
            return null;
        }
    }

    public void delete(Long id) {
        userService.deleteUser(id);
    }
}

