// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class OrganizationTechnology extends Thing {
    /** What it's for, if that was said. */
    public Area area() {
        return read("area", Area.class);
    }

    public OrganizationTechnology area(Area value) {
        put("area", value);
        return this;
    }

    public Long changed() {
        return read("changed", Long.class);
    }

    public OrganizationTechnology changed(Long value) {
        put("changed", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public OrganizationTechnology description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public OrganizationTechnology id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public OrganizationTechnology name(String value) {
        put("name", value);
        return this;
    }

    /** Whether it has one. It's under `…/picture`. */
    public Boolean picture() {
        return read("picture", Boolean.class);
    }

    public OrganizationTechnology picture(Boolean value) {
        put("picture", value);
        return this;
    }

    /** Why it was rejected. */
    public String reason() {
        return read("reason", String.class);
    }

    public OrganizationTechnology reason(String value) {
        put("reason", value);
        return this;
    }

    /** `private`, `proposed`, `accepted` or `rejected`: what became of the last time that it was proposed. */
    public String state() {
        return read("state", String.class);
    }

    public OrganizationTechnology state(String value) {
        put("state", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public OrganizationTechnology url(String value) {
        put("url", value);
        return this;
    }

    /** What the organization decided about it. Those that all have don't have any. */
    public Verdict verdict() {
        return read("verdict", Verdict.class);
    }

    public OrganizationTechnology verdict(Verdict value) {
        put("verdict", value);
        return this;
    }
}
