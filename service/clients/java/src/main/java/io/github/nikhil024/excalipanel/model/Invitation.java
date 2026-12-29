// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Invitation extends Thing {
    /** The name of whoever invited them. */
    public String by() {
        return read("by", String.class);
    }

    public Invitation by(String value) {
        put("by", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Invitation created(Long value) {
        put("created", value);
        return this;
    }

    public String email() {
        return read("email", String.class);
    }

    public Invitation email(String value) {
        put("email", value);
        return this;
    }

    public Long ends() {
        return read("ends", Long.class);
    }

    public Invitation ends(Long value) {
        put("ends", value);
        return this;
    }

    public Access everywhere() {
        return read("everywhere", Access.class);
    }

    public Invitation everywhere(Access value) {
        put("everywhere", value);
        return this;
    }

    public Map<String, Access> grants() {
        return readMap("grants", Access.class);
    }

    public Invitation grants(Map<String, Access> value) {
        put("grants", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Invitation id(String value) {
        put("id", value);
        return this;
    }

    /** What became of the last mail: `waiting`, `sent` or `failed`. Nothing if it's passed on by hand. */
    public String mail() {
        return read("mail", String.class);
    }

    public Invitation mail(String value) {
        put("mail", value);
        return this;
    }

    public Role role() {
        return read("role", Role.class);
    }

    public Invitation role(Role value) {
        put("role", value);
        return this;
    }

    /** `pending`, `expired`, `used` or `revoked`. */
    public String state() {
        return read("state", String.class);
    }

    public Invitation state(String value) {
        put("state", value);
        return this;
    }

    public Long times() {
        return read("times", Long.class);
    }

    public Invitation times(Long value) {
        put("times", value);
        return this;
    }

    /** When they were told last, and how often. */
    public Long told() {
        return read("told", Long.class);
    }

    public Invitation told(Long value) {
        put("told", value);
        return this;
    }
}
