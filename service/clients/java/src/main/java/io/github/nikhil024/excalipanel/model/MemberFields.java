// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to change of what a member may do. What's left out stays. */
public final class MemberFields extends Thing {
    /** For landscapes without a grant of their own, also for those that come later. */
    public Access everywhere() {
        return read("everywhere", Access.class);
    }

    public MemberFields everywhere(Access value) {
        put("everywhere", value);
        return this;
    }

    /** By landscape. Null takes a grant away, so that `everywhere` counts again. */
    public Map<String, Access> grants() {
        return readMap("grants", Access.class);
    }

    public MemberFields grants(Map<String, Access> value) {
        put("grants", value);
        return this;
    }

    /** `viewer` or `editor`. Only people make admins. */
    public Role role() {
        return read("role", Role.class);
    }

    public MemberFields role(Role value) {
        put("role", value);
        return this;
    }
}
