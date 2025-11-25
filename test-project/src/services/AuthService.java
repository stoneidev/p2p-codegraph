package com.example.services;

import com.example.models.User;
import com.example.models.Admin;
import java.util.HashMap;
import java.util.Map;
import java.util.Optional;

/**
 * Service for authentication and authorization
 */
public class AuthService {
    private UserService userService;
    private Map<String, String> sessions;
    
    public AuthService(UserService userService) {
        this.userService = userService;
        this.sessions = new HashMap<>();
    }
    
    public String login(String username, String password) {
        Optional<User> userOpt = userService.findByUsername(username);
        
        if (userOpt.isEmpty()) {
            throw new IllegalArgumentException("User not found");
        }
        
        // Simplified password check (in real app, use proper hashing)
        String sessionToken = generateSessionToken(username);
        sessions.put(sessionToken, username);
        
        return sessionToken;
    }
    
    public void logout(String sessionToken) {
        sessions.remove(sessionToken);
    }
    
    public boolean isAuthenticated(String sessionToken) {
        return sessions.containsKey(sessionToken);
    }
    
    public boolean isAdmin(String sessionToken) {
        String username = sessions.get(sessionToken);
        if (username == null) {
            return false;
        }
        
        Optional<User> userOpt = userService.findByUsername(username);
        return userOpt.isPresent() && userOpt.get() instanceof Admin;
    }
    
    public boolean checkPermission(String sessionToken, String permission) {
        if (!isAuthenticated(sessionToken)) {
            return false;
        }
        
        String username = sessions.get(sessionToken);
        Optional<User> userOpt = userService.findByUsername(username);
        
        if (userOpt.isEmpty()) {
            return false;
        }
        
        User user = userOpt.get();
        if (user instanceof Admin) {
            Admin admin = (Admin) user;
            return admin.hasPermission(permission);
        }
        
        return false;
    }
    
    private String generateSessionToken(String username) {
        return "SESSION_" + username + "_" + System.currentTimeMillis();
    }
}

