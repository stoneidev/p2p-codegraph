package com.example.models;

import java.util.Date;
import java.util.List;
import java.util.ArrayList;

/**
 * User model representing a system user
 */
public class User {
    private String id;
    private String username;
    private String email;
    private Date createdAt;
    private List<String> roles;
    
    public User(String id, String username, String email) {
        this.id = id;
        this.username = username;
        this.email = email;
        this.createdAt = new Date();
        this.roles = new ArrayList<>();
    }
    
    public String getId() {
        return id;
    }
    
    public String getUsername() {
        return username;
    }
    
    public String getEmail() {
        return email;
    }
    
    public void setEmail(String email) {
        this.email = email;
    }
    
    public Date getCreatedAt() {
        return createdAt;
    }
    
    public List<String> getRoles() {
        return roles;
    }
    
    public void addRole(String role) {
        if (!roles.contains(role)) {
            roles.add(role);
        }
    }
    
    public boolean hasRole(String role) {
        return roles.contains(role);
    }
}

