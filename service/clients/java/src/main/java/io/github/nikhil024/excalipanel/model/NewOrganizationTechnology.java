// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One that the organization has for itself. */
public final class NewOrganizationTechnology extends Thing {
    /** What it's for, if that isn't known by its name. */
    public Area area() {
        return read("area", Area.class);
    }

    public NewOrganizationTechnology area(Area value) {
        put("area", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public NewOrganizationTechnology description(String value) {
        put("description", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewOrganizationTechnology name(String value) {
        put("name", value);
        return this;
    }

    /** In base64: a PNG, JPEG, GIF, WebP, BMP or SVG of up to 4 MB. It can also be sent as it is, to `…/picture`. */
    public String picture() {
        return read("picture", String.class);
    }

    public NewOrganizationTechnology picture(String value) {
        put("picture", value);
        return this;
    }

    /** What the organization decided about it. */
    public Ring ring() {
        return read("ring", Ring.class);
    }

    public NewOrganizationTechnology ring(Ring value) {
        put("ring", value);
        return this;
    }

    /** A page about it. */
    public String url() {
        return read("url", String.class);
    }

    public NewOrganizationTechnology url(String value) {
        put("url", value);
        return this;
    }

    /** Why it was decided. Only along with `ring`. */
    public String why() {
        return read("why", String.class);
    }

    public NewOrganizationTechnology why(String value) {
        put("why", value);
        return this;
    }
}
