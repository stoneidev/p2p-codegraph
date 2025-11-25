package com.example.models;

import java.util.List;
import java.util.ArrayList;

/**
 * Admin user with elevated privileges
 */
public class Admin extends User {
    private List<String> permissions;
    private String department;
    
    public Admin(String id, String username, String email, String department) {
        super(id, username, email);
        this.department = department;
        this.permissions = new ArrayList<>();
        addRole("ADMIN");
    }
    
    public String getDepartment() {
        return department;
    }
    
    public void setDepartment(String department) {
        this.department = department;
    }
    
    public List<String> getPermissions() {
        return permissions;
    }
    
    public void addPermission(String permission) {
        if (!permissions.contains(permission)) {
            permissions.add(permission);
        }
    }
    
    public boolean hasPermission(String permission) {
        return permissions.contains(permission);
    }
}

