// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class TeamMember extends Thing {
    /** Only for admins. */
    public String email() {
        return read("email", String.class);
    }

    public TeamMember email(String value) {
        put("email", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TeamMember name(String value) {
        put("name", value);
        return this;
    }

    public String role() {
        return read("role", String.class);
    }

    public TeamMember role(String value) {
        put("role", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public TeamMember user(String value) {
        put("user", value);
        return this;
    }
}
