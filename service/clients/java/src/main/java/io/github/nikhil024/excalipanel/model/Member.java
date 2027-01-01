// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Somebody in an organization, with what they may do. */
public final class Member extends Thing {
    /** What they have by the teams that they're in, by landscape. The most of this and of what they have by themselves counts. */
    public Map<String, JsonNode> byTeams() {
        return readMap("byTeams", JsonNode.class);
    }

    public Member byTeams(Map<String, JsonNode> value) {
        put("byTeams", value);
        return this;
    }

    public String email() {
        return read("email", String.class);
    }

    public Member email(String value) {
        put("email", value);
        return this;
    }

    public Access everywhere() {
        return read("everywhere", Access.class);
    }

    public Member everywhere(Access value) {
        put("everywhere", value);
        return this;
    }

    public Map<String, Access> grants() {
        return readMap("grants", Access.class);
    }

    public Member grants(Map<String, Access> value) {
        put("grants", value);
        return this;
    }

    public Long joined() {
        return read("joined", Long.class);
    }

    public Member joined(Long value) {
        put("joined", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Member name(String value) {
        put("name", value);
        return this;
    }

    public Role role() {
        return read("role", Role.class);
    }

    public Member role(Role value) {
        put("role", value);
        return this;
    }

    /** When they were last there. 0 if they never were since they joined. */
    public Long seen() {
        return read("seen", Long.class);
    }

    public Member seen(Long value) {
        put("seen", value);
        return this;
    }

    public List<String> teams() {
        return readList("teams", String.class);
    }

    public Member teams(List<String> value) {
        put("teams", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public Member user(String value) {
        put("user", value);
        return this;
    }
}
