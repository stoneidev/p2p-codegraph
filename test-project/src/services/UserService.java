package com.example.services;

import com.example.models.User;
import com.example.utils.Validator;
import java.util.HashMap;
import java.util.Map;
import java.util.Optional;

/**
 * Service for managing user operations
 */
public class UserService {
    private Map<String, User> users;
    private int userIdCounter;
    
    public UserService() {
        this.users = new HashMap<>();
        this.userIdCounter = 1;
    }
    
    public User createUser(String username, String email) {
        if (!Validator.isValidUsername(username)) {
            throw new IllegalArgumentException("Invalid username");
        }
        
        if (!Validator.isValidEmail(email)) {
            throw new IllegalArgumentException("Invalid email");
        }
        
        String id = String.valueOf(userIdCounter++);
        User user = new User(id, username, email);
        users.put(id, user);
        
        return user;
    }
    
    public Optional<User> findById(String id) {
        return Optional.ofNullable(users.get(id));
    }
    
    public Optional<User> findByUsername(String username) {
        return users.values().stream()
            .filter(user -> user.getUsername().equals(username))
            .findFirst();
    }
    
    public void updateEmail(String userId, String newEmail) {
        if (!Validator.isValidEmail(newEmail)) {
            throw new IllegalArgumentException("Invalid email");
        }
        
        User user = users.get(userId);
        if (user != null) {
            user.setEmail(newEmail);
        }
    }
    
    public void deleteUser(String userId) {
        users.remove(userId);
    }
    
    public int getUserCount() {
        return users.size();
    }
}

