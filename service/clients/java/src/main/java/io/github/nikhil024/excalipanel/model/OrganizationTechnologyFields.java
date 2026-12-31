// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class OrganizationTechnologyFields extends Thing {
    /** What it's for. Null to go by what's known of it. */
    public Area area() {
        return read("area", Area.class);
    }

    public OrganizationTechnologyFields area(Area value) {
        put("area", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public OrganizationTechnologyFields description(String value) {
        put("description", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public OrganizationTechnologyFields name(String value) {
        put("name", value);
        return this;
    }

    /** In base64. Null or empty takes it away. */
    public String picture() {
        return read("picture", String.class);
    }

    public OrganizationTechnologyFields picture(String value) {
        put("picture", value);
        return this;
    }

    /** What the organization decided about it. Null takes it back. */
    public Ring ring() {
        return read("ring", Ring.class);
    }

    public OrganizationTechnologyFields ring(Ring value) {
        put("ring", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public OrganizationTechnologyFields url(String value) {
        put("url", value);
        return this;
    }

    /** Why it was decided. Only along with `ring`. */
    public String why() {
        return read("why", String.class);
    }

    public OrganizationTechnologyFields why(String value) {
        put("why", value);
        return this;
    }
}
