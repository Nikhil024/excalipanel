// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class TeamInfo extends Thing {
    public String color() {
        return read("color", String.class);
    }

    public TeamInfo color(String value) {
        put("color", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public TeamInfo description(String value) {
        put("description", value);
        return this;
    }

    /** What everybody in it may do, by landscape. Only for admins. */
    public Map<String, Access> grants() {
        return readMap("grants", Access.class);
    }

    public TeamInfo grants(Map<String, Access> value) {
        put("grants", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public TeamInfo id(String value) {
        put("id", value);
        return this;
    }

    public List<TeamMember> members() {
        return readList("members", TeamMember.class);
    }

    public TeamInfo members(List<TeamMember> value) {
        put("members", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TeamInfo name(String value) {
        put("name", value);
        return this;
    }
}
