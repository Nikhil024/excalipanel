// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Inviting extends Thing {
    /** Up to 50 mail addresses. */
    public List<String> emails() {
        return readList("emails", String.class);
    }

    public Inviting emails(List<String> value) {
        put("emails", value);
        return this;
    }

    /** For all landscapes, also those that come later. If nothing is said, `none`, so only those in `grants`. */
    public Access everywhere() {
        return read("everywhere", Access.class);
    }

    public Inviting everywhere(Access value) {
        put("everywhere", value);
        return this;
    }

    /** By landscape. */
    public Map<String, Access> grants() {
        return readMap("grants", Access.class);
    }

    public Inviting grants(Map<String, Access> value) {
        put("grants", value);
        return this;
    }

    /** `viewer` or `editor`. Only people make admins. */
    public Role role() {
        return read("role", Role.class);
    }

    public Inviting role(Role value) {
        put("role", value);
        return this;
    }
}
