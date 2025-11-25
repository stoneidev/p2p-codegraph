package com.example.controllers;

import com.example.models.User;
import com.example.services.UserService;
import com.example.services.AuthService;
import java.util.Optional;

/**
 * Controller for handling user-related HTTP requests
 */
public class UserController {
    private UserService userService;
    private AuthService authService;
    
    public UserController(UserService userService, AuthService authService) {
        this.userService = userService;
        this.authService = authService;
    }
    
    public User handleCreateUser(String username, String email, String sessionToken) {
        if (!authService.isAuthenticated(sessionToken)) {
            throw new SecurityException("Unauthorized");
        }
        
        return userService.createUser(username, email);
    }
    
    public User handleGetUser(String userId, String sessionToken) {
        if (!authService.isAuthenticated(sessionToken)) {
            throw new SecurityException("Unauthorized");
        }
        
        Optional<User> userOpt = userService.findById(userId);
        if (userOpt.isEmpty()) {
            throw new IllegalArgumentException("User not found");
        }
        
        return userOpt.get();
    }
    
    public void handleUpdateEmail(String userId, String newEmail, String sessionToken) {
        if (!authService.isAuthenticated(sessionToken)) {
            throw new SecurityException("Unauthorized");
        }
        
        // Check if user is admin or updating own email
        if (!authService.isAdmin(sessionToken)) {
            Optional<User> currentUser = userService.findById(userId);
            // Additional authorization logic would go here
        }
        
        userService.updateEmail(userId, newEmail);
    }
    
    public void handleDeleteUser(String userId, String sessionToken) {
        if (!authService.checkPermission(sessionToken, "DELETE_USER")) {
            throw new SecurityException("Insufficient permissions");
        }
        
        userService.deleteUser(userId);
    }
}

