// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What members.list can be asked with. */
public final class MembersListQuery extends Thing {
    public Role role() {
        return read("role", Role.class);
    }

    public MembersListQuery role(Role value) {
        put("role", value);
        return this;
    }

    /** Letters in the name, or for a key of an admin in the mail address. */
    public String text() {
        return read("text", String.class);
    }

    public MembersListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public MembersListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public MembersListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
